package vn.kotojp.app.update

import net.i2p.crypto.eddsa.EdDSAEngine
import net.i2p.crypto.eddsa.EdDSAPublicKey
import net.i2p.crypto.eddsa.spec.EdDSANamedCurveTable
import net.i2p.crypto.eddsa.spec.EdDSAPublicKeySpec
import java.security.MessageDigest
import java.util.Base64

internal object Ed25519Verifier {
    fun verify(
        messageBytes: ByteArray,
        signatureB64: String,
        publicKeyB64: String
    ): Boolean {
        return try {
            val pubBytes = Base64.getDecoder().decode(publicKeyB64.trim())
            val sigBytes = Base64.getDecoder().decode(signatureB64.trim())
            if (pubBytes.size != 32 || sigBytes.size != 64) return false

            val spec = EdDSANamedCurveTable.getByName(EdDSANamedCurveTable.ED_25519)
                ?: return false
            val pubKey = EdDSAPublicKey(EdDSAPublicKeySpec(pubBytes, spec))
            val verifier = EdDSAEngine(MessageDigest.getInstance(spec.hashAlgorithm))
            verifier.initVerify(pubKey)
            verifier.update(messageBytes)
            verifier.verify(sigBytes)
        } catch (_: Exception) {
            false
        }
    }
}
