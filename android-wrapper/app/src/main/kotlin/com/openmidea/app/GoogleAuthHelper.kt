package com.openmidea.app

import android.app.Activity
import android.content.Intent
import android.content.IntentSender
import com.google.android.gms.auth.api.identity.AuthorizationRequest
import com.google.android.gms.auth.api.identity.AuthorizationResult
import com.google.android.gms.auth.api.identity.Identity
import com.google.android.gms.common.api.Scope
import org.json.JSONObject
import java.io.File

class GoogleAuthHelper(private val activity: Activity) {
    private val driveScope = Scope("https://www.googleapis.com/auth/drive.appdata")
    private val stateFile = File(activity.filesDir, "gdrive_auth.json")
    private var seq: Long = 0L

    companion object {
        const val REQ_AUTHORIZE = 9410
    }

    private fun writeState(obj: JSONObject) {
        seq += 1
        obj.put("seq", seq)
        val tmp = File(activity.filesDir, "gdrive_auth.json.tmp")
        tmp.writeText(obj.toString())
        tmp.renameTo(stateFile)
    }

    private fun writeError(message: String) {
        writeState(JSONObject().put("status", "error").put("error", message))
    }

    private fun handleResult(result: AuthorizationResult) {
        val token = result.accessToken
        if (!token.isNullOrBlank()) {
            writeState(JSONObject().put("status", "ok").put("access_token", token))
        } else {
            writeError("Google no devolvio access_token.")
        }
    }

    fun requestAuthorization(interactive: Boolean) {
        val request = AuthorizationRequest.builder()
            .setRequestedScopes(listOf(driveScope))
            .build()

        Identity.getAuthorizationClient(activity)
            .authorize(request)
            .addOnSuccessListener { result ->
                if (result.hasResolution()) {
                    if (!interactive) {
                        writeError("Se requiere volver a autorizar Google.")
                        return@addOnSuccessListener
                    }
                    val pendingIntent = result.pendingIntent
                    if (pendingIntent == null) {
                        writeError("Sin ventana de autorizacion de Google.")
                        return@addOnSuccessListener
                    }
                    try {
                        activity.startIntentSenderForResult(
                            pendingIntent.intentSender,
                            REQ_AUTHORIZE,
                            null,
                            0,
                            0,
                            0,
                            null,
                        )
                    } catch (e: IntentSender.SendIntentException) {
                        writeError("No se pudo abrir Google: ${e.message}")
                    }
                } else {
                    handleResult(result)
                }
            }
            .addOnFailureListener { e ->
                writeError(e.message ?: "Error al autorizar con Google Play Services.")
            }
    }

    fun signOut() {
        writeState(JSONObject().put("status", "signed_out"))
    }

    fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?): Boolean {
        if (requestCode != REQ_AUTHORIZE) return false
        if (resultCode != Activity.RESULT_OK || data == null) {
            writeError("Autorizacion de Google cancelada.")
            return true
        }
        try {
            val result = Identity.getAuthorizationClient(activity)
                .getAuthorizationResultFromIntent(data)
            handleResult(result)
        } catch (e: Exception) {
            writeError(e.message ?: "Error procesando respuesta de Google.")
        }
        return true
    }
}
