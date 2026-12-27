import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

abstract class SharedExtensionScripts : DefaultTask() {
    @get:InputFile
    abstract val youtube: RegularFileProperty

    @get:InputFile
    abstract val hider: RegularFileProperty

    @get:InputFiles
    abstract val selectors: ConfigurableFileCollection

    @get:OutputDirectory
    abstract val assets: DirectoryProperty

    @TaskAction
    fun copy() {
        val rules = selectors.files.associate { it.nameWithoutExtension to it.readLines().joinToString(",") }
        val script = assets.file("extension/protection.js").get().asFile
        script.parentFile.mkdirs()
        script.writeText("const protection = ${groovy.json.JsonOutput.toJson(rules)};")
        youtube.get().asFile.copyTo(assets.file("extension/youtube.js").get().asFile, overwrite = true)
        hider.get().asFile.copyTo(assets.file("extension/hider.js").get().asFile, overwrite = true)
    }
}

data class ReleaseKey(val store: File, val storePassword: String, val alias: String, val keyPassword: String)

val RELEASE_KEY_FILE: File = rootProject.file("../secrets/android-release.properties")

fun required(name: String): String = System.getenv(name) ?: error("$name is not set")

fun keyFromEnvironment(): ReleaseKey? {
    val store = System.getenv("MAGPIE_KEYSTORE_PATH") ?: return null
    return ReleaseKey(
        store = file(store),
        storePassword = required("MAGPIE_KEYSTORE_PASSWORD"),
        alias = required("MAGPIE_KEY_ALIAS"),
        keyPassword = required("MAGPIE_KEY_PASSWORD"),
    )
}

fun keyFromFile(): ReleaseKey? {
    if (!RELEASE_KEY_FILE.isFile) return null
    val properties = Properties().apply { RELEASE_KEY_FILE.inputStream().use(::load) }
    fun property(name: String): String = properties.getProperty(name) ?: error("$name is missing from $RELEASE_KEY_FILE")
    return ReleaseKey(
        store = RELEASE_KEY_FILE.resolveSibling(property("storeFile")),
        storePassword = property("storePassword"),
        alias = property("keyAlias"),
        keyPassword = property("keyPassword"),
    )
}

val releaseKey: ReleaseKey? = keyFromEnvironment() ?: keyFromFile()

fun option(name: String): String? = findProperty(name) as String?

val sharedExtensionScripts = tasks.register<SharedExtensionScripts>("sharedExtensionScripts") {
    selectors.from(listOf("banners", "annoyances").map { rootProject.file("../crates/magpie-engine/src/blocker/$it.txt") })
    youtube = rootProject.file("../crates/magpie-engine/src/blocker/youtube.js")
    hider = rootProject.file("../crates/magpie-engine/src/blocker/hider.js")
    assets = layout.buildDirectory.dir("generated/sharedExtensionScripts")
}

android {
    namespace = "app.magpie.browser"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        applicationId = "app.magpie.browser"
        minSdk = 26
        targetSdk = 35
        versionCode = option("magpieVersionCode")?.toInt() ?: 5
        versionName = option("magpieVersionName") ?: "0.1.4"
        buildConfigField("String", "BUILD_SHA", "\"${option("magpieBuildSha").orEmpty()}\"")
    }

    signingConfigs {
        releaseKey?.let { key ->
            create("release") {
                storeFile = key.store
                storePassword = key.storePassword
                keyAlias = key.alias
                keyPassword = key.keyPassword
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "x86_64")
            isUniversalApk = false
        }
    }

    buildFeatures {
        buildConfig = true
        compose = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(sharedExtensionScripts, SharedExtensionScripts::assets)
    }
}

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.swiperefreshlayout)
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    implementation(libs.compose.icons)
    implementation(libs.coroutines.android)
    implementation(libs.geckoview)
    implementation(libs.gson)
    debugImplementation(libs.compose.tooling)

    testImplementation(libs.junit)
    testImplementation(libs.coroutines.test)
    testImplementation(libs.json)
}
