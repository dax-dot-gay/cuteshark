{
    pkgs,
    lib,
    config,
    ...
}:
let
  ndkVersion = "26.1.10909125";
in
{
    packages = with pkgs; [
        git
        cargo-autoinherit
        cargo-tauri
        pkg-config
        librsvg
        webkitgtk_4_1
        jdk17
    ];
    android = {
        enable = true;
        platforms.version = ["34" "36"];
        buildTools.version = [ "34.0.0" "36.0.0" ];
        ndk = {
            enable = true;
            version = [ndkVersion];
        };
    };
    languages.rust = {
        enable = true;
        channel = "stable";
        targets = [
            "x86_64-unknown-linux-gnu"
            "aarch64-apple-darwin"
            "x86_64-pc-windows-msvc"
            "aarch64-linux-android"
            "x86_64-linux-android"
        ];
    };
    languages.typescript.enable = true;
    languages.javascript = {
        enable = true;
        pnpm = {
            enable = true;
            install.enable = true;
        };
        nodejs.enable = true;
    };
    scripts.dev.exec = ''
        cd "$(git rev-parse --show-toplevel)/apps/cuteshark-app"
        pnpm install
        cargo tauri dev
    '';
    scripts.mobiledev.exec = ''
        cd "$(git rev-parse --show-toplevel)/apps/cuteshark-app"
        pnpm install
        $ANDROID_HOME/platform-tools/adb connect 192.168.240.112:5555
        cargo tauri android dev
    '';
    scripts.tauri.exec = ''
        cd "$(git rev-parse --show-toplevel)/apps/cuteshark-app"
        cargo tauri $@
    '';
    scripts.cargo-add.exec = ''
        cd "$(git rev-parse --show-toplevel)"
        cargo add --package cuteshark-app $@
        cargo autoinherit
    '';
    scripts.cargo-remove.exec = ''
        cd "$(git rev-parse --show-toplevel)"
        cargo remove --package=cuteshark-app $@
        cargo autoinherit
    '';
    scripts.pnpm-add.exec = ''
        cd "$(git rev-parse --show-toplevel)/apps/cuteshark-app"
        pnpm add $@
    '';
    scripts.pnpm-remove.exec = ''
        cd "$(git rev-parse --show-toplevel)/apps/cuteshark-app"
        pnpm remove $@
    '';
    env = lib.optionalAttrs pkgs.stdenv.isLinux {
        GTK_MODULES = "";
        GIO_EXTRA_MODULES = "";
        ANDROID_SDK_ROOT = "${config.env.ANDROID_HOME}";
        NDK_HOME = "${config.env.ANDROID_HOME}/ndk/${ndkVersion}";
        GRADLE_OPTS = lib.mkForce "-Dorg.gradle.project.android.aapt2FromMavenOverride=${config.env.ANDROID_HOME}/build-tools/36.0.0/aapt2";
        JAVA_HOME = lib.mkForce "${pkgs.jdk17.home}";
    };
}
