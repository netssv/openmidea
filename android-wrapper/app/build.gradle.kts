plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.openmidea.app"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.openmidea.app"
        minSdk = 24
        targetSdk = 34
        versionCode = 16777473
        versionName = "0.2.0"

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    sourceSets {
        getByName("main") {
            res.srcDirs("../../android-app/res")
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }

    signingConfigs {
        val ksPath = System.getenv("OPENMIDEA_KEYSTORE_PATH")
        val ksPass = System.getenv("OPENMIDEA_KEYSTORE_PASS")
        if (!ksPath.isNullOrBlank() && !ksPass.isNullOrBlank() && file(ksPath).exists()) {
            create("release") {
                storeFile = file(ksPath)
                storePassword = ksPass
                keyAlias = System.getenv("OPENMIDEA_KEY_ALIAS")?.takeIf { it.isNotBlank() } ?: "openmidea"
                keyPassword = ksPass
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

dependencies {
    implementation("com.google.android.gms:play-services-auth:21.2.0")
}
