import java.util.Base64

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "io.github.rhavans.regem"
    compileSdk = 35

    defaultConfig {
        // Exactly 10 characters. Termux packages hard-code com.termux (also 10),
        // and the relocation rules in FIX-0.1 depend on equal length.
        applicationId = "com.regemx"
        minSdk = 24
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
        // AGENTS.md says ask Reza before changing targetSdk from upstream's 28.
        targetSdk = 28
        versionCode = 1
        versionName = "0.1.0"
    }

    signingConfigs {
        create("release") {
            val encoded = System.getenv("REGEM_KEYSTORE_B64")
            if (!encoded.isNullOrBlank()) {
                val keystoreFile = file("$buildDir/release.keystore")
                keystoreFile.parentFile.mkdirs()
                keystoreFile.writeBytes(Base64.getDecoder().decode(encoded))
                storeFile = keystoreFile
                storePassword = System.getenv("REGEM_STORE_PASSWORD")
                keyAlias = System.getenv("REGEM_KEY_ALIAS")
                keyPassword = System.getenv("REGEM_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            if (!System.getenv("REGEM_KEYSTORE_B64").isNullOrBlank()) {
                signingConfig = signingConfigs.getByName("release")
            }
            isMinifyEnabled = false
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
    kotlinOptions {
        jvmTarget = "17"
    }
    buildFeatures {
        compose = true
    }
    lint {
        // targetSdk stays 28 by project rule in AGENTS.md. This check enforces a
        // Google Play policy that does not apply to a sideloaded APK.
        disable += "ExpiredTargetSdkVersion"
    }
    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.material3)
    implementation(libs.commons.compress)
    implementation(libs.xz)
    testImplementation(libs.junit)
}
