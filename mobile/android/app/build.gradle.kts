plugins {
    id("com.android.application")
}

android {
    namespace = "com.powertycoon.game"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.powertycoon.game"
        minSdk = 28
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        // Must match the targets passed to `cargo ndk -t ...` in CI.
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            // libpower_tycoon_mobile.so is written here by `cargo ndk -o`.
            jniLibs.srcDirs("src/main/jniLibs")
            assets.srcDirs("../../../assets")
        }
    }
}

dependencies {
    // Align kotlin-stdlib-jdk7/jdk8 (pulled in at 1.6.x by AndroidX) with kotlin-stdlib 1.8.x;
    // without this, checkDebugDuplicateClasses fails.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
    implementation("androidx.appcompat:appcompat:1.7.0")
    // MUST match the GameActivity version supported by the `android-activity` crate in
    // Cargo.lock (0.6.1 -> "GameActivity 4.4.0", see its README). Do NOT enable prefab:
    // android-activity brings its own native glue.
    implementation("androidx.games:games-activity:4.4.0")
}
