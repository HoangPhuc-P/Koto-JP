package vn.kotojp.app.update

internal object Ed25519Verifier {
    fun verify(
        messageBytes: ByteArray,
        signatureB64: String,
        publicKeyB64: String
    ): Boolean = false
}
