package com.openmidea.app

import android.app.NativeActivity
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import java.io.File

class MainActivity : NativeActivity() {
    private lateinit var authHelper: GoogleAuthHelper
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var cmdFile: File

    private val pollRunnable = object : Runnable {
        override fun run() {
            checkCommandFile()
            handler.postDelayed(this, 300L)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        authHelper = GoogleAuthHelper(this)
        cmdFile = File(filesDir, "gdrive_cmd.txt")
    }

    override fun onResume() {
        super.onResume()
        handler.post(pollRunnable)
    }

    override fun onPause() {
        handler.removeCallbacks(pollRunnable)
        super.onPause()
    }

    private fun checkCommandFile() {
        if (!cmdFile.exists()) return
        val cmd = try {
            cmdFile.readText().trim()
        } catch (_: Exception) {
            ""
        } finally {
            cmdFile.delete()
        }
        when (cmd) {
            "auth" -> authHelper.requestAuthorization(interactive = true)
            "refresh" -> authHelper.requestAuthorization(interactive = false)
            "signout" -> authHelper.signOut()
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (authHelper.onActivityResult(requestCode, resultCode, data)) return
        super.onActivityResult(requestCode, resultCode, data)
    }
}
