plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "app.funput.funput.keyboard"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }

    defaultConfig {
        minSdk = 26
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
}

dependencies {
    implementation(project(":theme-runtime"))
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.customview)
    testImplementation(libs.junit)
    testImplementation(libs.robolectric)
}

androidComponents.beforeVariants {
    (it as com.android.build.api.variant.HasUnitTestBuilder).enableUnitTest = true
}
