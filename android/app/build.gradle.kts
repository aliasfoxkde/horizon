plugins {
    id("com.android.application")
}

val keystorePath = System.getenv("HORIZON_KEYSTORE")

android {
    namespace = "dev.horizon.game"
    compileSdk = 35
    ndkVersion = "27.2.12479018"

    defaultConfig {
        applicationId = "dev.horizon.game"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
    }

    // The Rust library is built by cargo-ndk into src/main/jniLibs.
    sourceSets["main"].jniLibs.srcDir("src/main/jniLibs")

    signingConfigs {
        if (keystorePath != null) {
            create("release") {
                storeFile = file(keystorePath)
                storePassword = System.getenv("HORIZON_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("HORIZON_KEY_ALIAS")
                keyPassword = System.getenv("HORIZON_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            if (keystorePath != null) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
}
