package app.funput.build

/** One Android ABI that funput-jni is cross-compiled for. */
data class RustAndroidTarget(
    /** Suffix of the Gradle task name, e.g. `buildRustArm64Release`. */
    val taskSuffix: String,
    val rustTriple: String,
    val abi: String,
)

/**
 * Every ABI that ships libfunput_jni.so. The app packages exactly these ABIs: a device
 * whose ABI has other native libraries but not the engine installs fine and then crashes
 * the moment the keyboard starts (issue #828, a 32-bit Redmi 9A).
 */
val rustAndroidTargets = listOf(
    RustAndroidTarget("Arm64", "aarch64-linux-android", "arm64-v8a"),
    RustAndroidTarget("Armv7", "armv7-linux-androideabi", "armeabi-v7a"),
    RustAndroidTarget("X8664", "x86_64-linux-android", "x86_64"),
)

val rustAndroidAbis: Set<String> = rustAndroidTargets.map(RustAndroidTarget::abi).toSet()
