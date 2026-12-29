import groovy.json.JsonSlurper
import java.io.File
import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties().apply {
    if (keystorePropertiesFile.exists()) {
        val clean = keystorePropertiesFile.readText(Charsets.UTF_8).removePrefix("\uFEFF")
        clean.reader().use { load(it) }
    }
}

fun signingProp(propKey: String, envKey: String): String? =
    (keystoreProperties.getProperty(propKey) ?: System.getenv(envKey))?.takeIf { it.isNotBlank() }

val releaseStoreFile = signingProp("storeFile", "ANDROID_KEYSTORE_PATH")
val releaseStorePassword = signingProp("storePassword", "ANDROID_KEYSTORE_PASSWORD")
val releaseKeyAlias = signingProp("keyAlias", "ANDROID_KEY_ALIAS")
val releaseKeyPassword = signingProp("keyPassword", "ANDROID_KEY_PASSWORD")
val hasReleaseSigning = !releaseStoreFile.isNullOrBlank() &&
    rootProject.file(releaseStoreFile).exists() &&
    !releaseStorePassword.isNullOrBlank() &&
    !releaseKeyAlias.isNullOrBlank() &&
    !releaseKeyPassword.isNullOrBlank()

val releaseConfigFile = rootProject.file("../release.config.json")
@Suppress("UNCHECKED_CAST")
val releaseConfig: Map<String, Any> = if (releaseConfigFile.exists()) {
    JsonSlurper().parse(releaseConfigFile) as Map<String, Any>
} else {
    emptyMap()
}

val embeddedGithubRepo = (System.getenv("KOTOJP_GITHUB_REPO")?.takeIf { it.isNotBlank() }
    ?: releaseConfig["github_repo"]?.toString()
    ?: "HoangPhuc-P/Koto-JP").trim()

val embeddedUpdatePublicKey = (System.getenv("KOTOJP_UPDATE_PUBKEY")?.takeIf { it.isNotBlank() }
    ?: releaseConfig["update_public_key_ed25519"]?.toString()
    ?: "").trim()

fun escapeBuildConfigString(value: String): String =
    value
        .replace("\\", "\\\\")
        .replace("\"", "\\\"")
        .replace("\n", "\\n")
        .replace("\r", "\\r")

val allowUnsignedRelease = (project.findProperty("kotojp.allowUnsignedRelease")?.toString()
    ?: System.getenv("KOTOJP_ALLOW_UNSIGNED_RELEASE"))
    ?.equals("true", ignoreCase = true) == true

android {
    namespace = "vn.kotojp.app"
    compileSdk = 35

    defaultConfig {
        applicationId = "vn.kotojp.app"
        minSdk = 26
        targetSdk = 35
        versionCode = 16
        versionName = "4.3.0"

        buildConfigField("String", "GITHUB_REPO", "\"${escapeBuildConfigString(embeddedGithubRepo)}\"")
        buildConfigField("String", "UPDATE_PUBLIC_KEY", "\"${escapeBuildConfigString(embeddedUpdatePublicKey)}\"")

        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    signingConfigs {
        if (hasReleaseSigning && releaseStoreFile != null) {
            create("release") {
                storeFile = rootProject.file(releaseStoreFile)
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
                enableV1Signing = true
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    flavorDimensions += "distribution"

    productFlavors {
        create("play") {
            dimension = "distribution"
            buildConfigField("boolean", "ENABLE_SELF_UPDATER", "false")
        }
        create("sideload") {
            dimension = "distribution"
            buildConfigField("boolean", "ENABLE_SELF_UPDATER", "true")
            proguardFile("src/sideload/proguard-rules.pro")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    androidResources {
        noCompress += "gzbin"
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
}

// Rename runtime *.json.gz -> *.json.gzbin so AGP's mergeAssets does not auto-gunzip and strip .gz.
val runtimeAssetPacks = listOf(
    "vocab_data.json.gz",
    "dict_core.json.gz",
    "kanji_joyo.json.gz",
    "grammar_n5_n1.json.gz",
    "reading_n5_n1.json.gz"
)
val runtimeAssetPackSet = runtimeAssetPacks.toSet()

abstract class CopyRawGzipAssetsTask : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sourceFiles: ConfigurableFileCollection

    @get:Input
    abstract val allowedNames: SetProperty<String>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun copy() {
        val allowed = allowedNames.get()
        val out = outputDir.get().asFile
        if (out.exists()) {
            out.deleteRecursively()
        }
        out.mkdirs()
        sourceFiles.files
            .filter { it.isFile && it.name in allowed }
            .forEach { src ->
                val targetName = src.name.removeSuffix(".gz") + ".gzbin"
                src.copyTo(File(out, targetName), overwrite = true)
            }
    }
}

androidComponents {
    onVariants { variant ->
        val taskName = "copyRawGzipAssets${variant.name.replaceFirstChar { it.uppercase() }}"
        val copyTask = tasks.register<CopyRawGzipAssetsTask>(taskName) {
            sourceFiles.from(
                fileTree(rootProject.file("../data")) {
                    include(runtimeAssetPacks)
                }
            )
            allowedNames.set(runtimeAssetPacks.toSet())
            outputDir.set(layout.buildDirectory.dir("generated/kotojpAssets/${variant.name}"))
        }
        variant.sources.assets?.addGeneratedSourceDirectory(
            copyTask,
            CopyRawGzipAssetsTask::outputDir
        )
    }
}

gradle.taskGraph.whenReady {
    val isReleaseArtifactTask = allTasks.any { task ->
        task.project == project &&
            Regex("""^(assemble|bundle).*Release$""").matches(task.name)
    }
    if (isReleaseArtifactTask && !hasReleaseSigning && !allowUnsignedRelease) {
        throw GradleException(
            "Release signing config is missing. Configure keystore.properties / ANDROID_KEYSTORE_* env vars, " +
                "or pass -Pkotojp.allowUnsignedRelease=true for an explicitly unsigned build."
        )
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.10.01")
    implementation(composeBom)

    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")

    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.material3:material3")

    // WorkManager for SRS daily reminder notifications
    implementation("androidx.work:work-runtime-ktx:2.10.0")
    // Glance for Home Screen Widget
    implementation("androidx.glance:glance-appwidget:1.1.1")

    // Offline CameraX + ZXing QR scanner for LAN 2-way sync (zero Google Play Services)
    val cameraxVersion = "1.4.0"
    implementation("androidx.camera:camera-core:$cameraxVersion")
    implementation("androidx.camera:camera-camera2:$cameraxVersion")
    implementation("androidx.camera:camera-lifecycle:$cameraxVersion")
    implementation("androidx.camera:camera-view:$cameraxVersion")
    implementation("com.google.zxing:core:3.5.3")

    "sideloadImplementation"("net.i2p.crypto:eddsa:0.3.0")

    // UniFFI Kotlin runtime dependency (JNA AAR)
    implementation("net.java.dev.jna:jna:5.15.0@aar")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.9.0")
}
