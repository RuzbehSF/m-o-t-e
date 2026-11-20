import java.util.Properties
import java.io.File
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

// Keep release credentials outside the repository. A separate ignored file avoids
// collisions with Android SDK's local.properties and is always read by Gradle.
val moteSigningPathProperties = Properties().apply {
    val signingPathFile = rootProject.file("mote.local.properties")
    if (signingPathFile.isFile) {
        signingPathFile.inputStream().use { load(it) }
    }
}
val releaseSigningPropertiesPath = moteSigningPathProperties.getProperty("mote.android.signingProperties")
    ?: providers.gradleProperty("MOTE_ANDROID_SIGNING_PROPERTIES").orNull
    ?: System.getenv("MOTE_ANDROID_SIGNING_PROPERTIES")
    ?: System.getenv("LOCALAPPDATA")?.let { File(it, "MOTE/signing/keystore.properties").absolutePath }
    ?: File(System.getProperty("user.home"), ".mote/signing/keystore.properties").absolutePath
val releaseSigningPropertiesFile = File(releaseSigningPropertiesPath)
val releaseSigningProperties = Properties()
val releaseSigningConfigured = releaseSigningPropertiesFile.isFile
if (releaseSigningConfigured) {
    releaseSigningPropertiesFile.inputStream().use { releaseSigningProperties.load(it) }
}

fun requiredReleaseSigningProperty(name: String): String =
    releaseSigningProperties.getProperty(name)?.takeIf { it.isNotBlank() }
        ?: throw GradleException("Missing '$name' in $releaseSigningPropertiesPath")

android {
    compileSdk = 37
    namespace = "app.mote.player"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "app.mote.player"
        minSdk = 24
        targetSdk = 37
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1000000").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0.0")
    }
    if (releaseSigningConfigured) {
        signingConfigs {
            create("moteRelease") {
                keyAlias = requiredReleaseSigningProperty("keyAlias")
                keyPassword = requiredReleaseSigningProperty("keyPassword")
                storeFile = File(requiredReleaseSigningProperty("storeFile"))
                storePassword = requiredReleaseSigningProperty("storePassword")
            }
        }
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            if (releaseSigningConfigured) {
                signingConfig = signingConfigs.getByName("moteRelease")
            }
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

// Never produce an accidentally unsigned release package when local signing credentials
// have not been provisioned on this machine.
gradle.taskGraph.whenReady {
    val releasePackageRequested = allTasks.any { task ->
        task.name.contains("Release", ignoreCase = true) &&
            listOf("assemble", "bundle", "package").any { prefix ->
                task.name.startsWith(prefix, ignoreCase = true)
            }
    }
    if (releasePackageRequested && !releaseSigningConfigured) {
        throw GradleException(
            "Android release signing is not configured. Provision $releaseSigningPropertiesPath first."
        )
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.media3:media3-exoplayer:1.11.1")
    implementation("androidx.media3:media3-session:1.11.1")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))

