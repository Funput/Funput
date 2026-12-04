import app.funput.build.BuildRustJniTask
import app.funput.build.BuildLexiconTask
import app.funput.build.rustAndroidAbis
import app.funput.build.rustAndroidTargets

plugins {
    alias(libs.plugins.android.library)
}

val rustWorkspace = rootProject.projectDir.resolve("../..")

android {
    namespace = "app.funput.funput.ime"
    ndkVersion = "29.0.14206865"
    compileSdk {
        version = release(37) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        minSdk = 26
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
        ndk {
            abiFilters += rustAndroidAbis
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
}

dependencies {
    implementation(project(":keyboard-ui"))
    implementation(project(":shortcut-store"))
    implementation(project(":theme-store"))
    implementation(libs.androidx.datastore.preferences)
    implementation(libs.mlkit.genai.speech)
    implementation(libs.kotlinx.coroutines.android)
    testImplementation(libs.junit)
    testImplementation(libs.json)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.espresso.core)
}

androidComponents.beforeVariants {
    (it as com.android.build.api.variant.HasUnitTestBuilder).enableUnitTest = true
    (it as com.android.build.api.variant.HasAndroidTestBuilder).enableAndroidTest = true
}

androidComponents.onVariants { variant ->
    val lexicon = tasks.register<BuildLexiconTask>("buildLexicon${variant.name.replaceFirstChar(Char::uppercase)}") {
        buildScript.set(rootProject.layout.projectDirectory.file("scripts/build-lexicon.sh"))
        workspaceDirectory.set(rustWorkspace)
        outputDirectory.set(layout.buildDirectory.dir("generated/lexicon/${variant.name}"))
        sources.from(fileTree(rustWorkspace) {
            include("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
            include("crates/**/Cargo.toml", "crates/**/src/**/*.rs")
            include("crates/funput-suggestions/data/lexicon/en.tsv", "crates/funput-suggestions/data/lexicon/NOTICE.md")
        })
    }
    variant.sources.assets?.addGeneratedSourceDirectory(lexicon, BuildLexiconTask::outputDirectory)
    val profile = if (variant.buildType == "release") "release" else "debug"
    rustAndroidTargets.forEach { target ->
        val task = tasks.register<BuildRustJniTask>(
            "buildRust${target.taskSuffix}${variant.name.replaceFirstChar(Char::uppercase)}",
        ) {
            group = "build"
            description = "Builds funput-jni for ${target.abi} ($profile)."
            rustTarget.set(target.rustTriple)
            abi.set(target.abi)
            cargoProfile.set(profile)
            ndkVersion.set(android.ndkVersion)
            buildScript.set(rootProject.layout.projectDirectory.file("scripts/build-rust-jni.sh"))
            workspaceDirectory.set(rustWorkspace)
            rustSources.from(
                rustWorkspace.resolve("Cargo.toml"),
                rustWorkspace.resolve("Cargo.lock"),
                fileTree(rustWorkspace.resolve("crates/funput-core")) { include("Cargo.toml", "src/**/*.rs") },
                fileTree(rustWorkspace.resolve("crates/funput-engine")) { include("Cargo.toml", "src/**/*.rs") },
                fileTree(rustWorkspace.resolve("crates/funput-suggestions")) {
                    include("Cargo.toml", "src/**/*.rs")
                },
                fileTree(rustWorkspace.resolve("crates/funput-jni")) { include("Cargo.toml", "src/**/*.rs") },
            )
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(
            task,
            BuildRustJniTask::outputDirectory,
        )
    }
}
