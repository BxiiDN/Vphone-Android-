pluginManagement {
    repositories {
        google()
        mavenCentral()
        // Google's own mirror of Maven Central, for when Central does not serve a file to the build machine.
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
        // Google's own mirror of Maven Central, for when Central does not serve a file to the build machine.
        maven("https://maven-central.storage-download.googleapis.com/maven2/")
    }
}

rootProject.name = "vphone-android"
include(":app")
