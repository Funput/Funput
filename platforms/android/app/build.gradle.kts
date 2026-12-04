import app.funput.build.rustAndroidAbis
import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.roborazzi)
}

android {
    namespace = "app.funput.funput"
    // The app module, not :ime, owns stripReleaseDebugSymbols and
    // extractReleaseNativeSymbolTables, and those resolve their NDK from *this*
    // module's ndkVersion. Left unset it falls back to AGP's default NDK; when the
    // runner image stopped shipping that version, both tasks quietly packaged
    // libfunput_jni.so unstripped with no symbol table, and the deploy failed on
    // missing symbols. Keep it identical to ime/build.gradle.kts.
    ndkVersion = "29.0.14206865"
    compileSdk {
        version = release(37) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        applicationId = "app.funput.funput"
        minSdk = 26
        targetSdk = 37
        // deploy-android.yml passes both: the marketing version you type when you run
        // it, and a build number derived from the run number. Neither is committed, so
        // shipping needs no version bump in the tree and two deploys can never claim
        // the same build number. The literals below are only what a local build gets.
        versionCode = providers.gradleProperty("funput.versionCode").orNull?.toInt() ?: 27
        versionName = providers.gradleProperty("funput.versionName").orNull ?: "1.2026.70"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // Dependencies ship native libraries for more ABIs than the engine. Package
        // only the ABIs that carry libfunput_jni.so, so no device installs without it.
        ndk {
            abiFilters += rustAndroidAbis
        }
    }

    // Release signing is read from keystore.properties (git-ignored). When the file is
    // absent — CI, contributors, local debug builds — no release signing config exists and
    // the release artifact stays unsigned instead of failing configuration.
    signingConfigs {
        val keystorePropertiesFile = rootProject.file("keystore.properties")
        if (keystorePropertiesFile.exists()) {
            val keystoreProperties = Properties().apply {
                keystorePropertiesFile.inputStream().use { load(it) }
            }
            create("release") {
                // rootProject.file, not file: keystore.properties.example documents
                // storeFile as relative to platforms/android/, and the key really does
                // live there, but Project.file resolves against *this module*, so the
                // documented path pointed at app/upload-keystore.jks and found nothing.
                // An absolute path — what CI writes — is unaffected either way.
                storeFile = rootProject.file(keystoreProperties.getProperty("storeFile"))
                storePassword = keystoreProperties.getProperty("storePassword")
                keyAlias = keystoreProperties.getProperty("keyAlias")
                keyPassword = keystoreProperties.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        debug {
            // Install beside a Play-signed app for device acceptance without replacing its data.
            if (providers.gradleProperty("funput.speechTestApp").orNull.toBoolean()) {
                applicationIdSuffix = ".speechtest"
                resValue("string", "app_name", "Funput Speech Test")
                resValue("string", "funput_ime_name", "Funput Speech Test")
            }
            resValue("string", "debug_application_id", "app.funput.funput${applicationIdSuffix.orEmpty()}")
        }
        release {
            optimization {
                enable = true
            }
            signingConfig = signingConfigs.findByName("release")
            // What actually fixes Play's "no debug symbols" warning is
            // [profile.android] in the workspace manifest: AGP already extracts
            // symbols into the bundle by default, and it was faithfully extracting
            // the nothing that `strip = "symbols"` had left behind — a .sym file
            // byte-for-byte the size of the stripped .so. Naming the level here is
            // belt and braces: an AGP default that changes cannot quietly drop
            // symbols from a release, and SYMBOL_TABLE pins the trade — function
            // names, no line numbers. The .so delivered to devices is stripped
            // either way, so this costs the download nothing.
            ndk {
                debugSymbolLevel = "SYMBOL_TABLE"
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
    buildFeatures {
        compose = true
        resValues = true
    }
    // Robolectric renders the app's own resources and fonts in JVM screenshot tests.
    testOptions.unitTests.isIncludeAndroidResources = true
}

dependencies {
    debugImplementation(project(":keyboard-ui"))
    implementation(project(":ime"))
    implementation(project(":funput-ui"))
    implementation(project(":shortcut-store"))
    implementation(project(":keyboard-renderer"))
    implementation(project(":theme-runtime"))
    implementation(project(":theme-store"))

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.browser)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.core.splashscreen)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    testImplementation(libs.junit)
    testImplementation(libs.json)
    testImplementation(project(":ui-testing"))
    androidTestImplementation(libs.androidx.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    debugImplementation(libs.androidx.compose.ui.tooling)
}

androidComponents.beforeVariants {
    (it as com.android.build.api.variant.HasUnitTestBuilder).enableUnitTest = true
}
