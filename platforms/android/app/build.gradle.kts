plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

apply(from = "app_config.gradle.kts")

val adonAppId = extra["adonApplicationId"] as String
val adonVerName = extra["adonVersionName"] as String
val adonVerCode = (extra["adonVersionCode"] as Number).toInt()
val adonAppName = extra["adonAppName"] as String

android {
    namespace = "dev.adon.host"
    compileSdk = 35

    defaultConfig {
        applicationId = adonAppId
        minSdk = 26
        targetSdk = 35
        versionCode = adonVerCode
        versionName = adonVerName
        manifestPlaceholders["appLabel"] = adonAppName

        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    signingConfigs {
        val ksPath = System.getenv("ADON_ANDROID_KEYSTORE")
        if (!ksPath.isNullOrBlank()) {
            create("release") {
                storeFile = file(ksPath)
                storePassword = System.getenv("ADON_ANDROID_KEYSTORE_PASSWORD") ?: ""
                keyAlias = System.getenv("ADON_ANDROID_KEY_ALIAS") ?: ""
                keyPassword = System.getenv("ADON_ANDROID_KEY_PASSWORD") ?: ""
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.findByName("release")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets["main"].jniLibs.srcDirs("src/main/jniLibs")
    sourceSets["main"].kotlin.srcDirs("src/main/kotlin")
}

dependencies {
    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-ktx:1.9.3")
}
