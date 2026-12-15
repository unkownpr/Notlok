fn main() {
    // Compile the Swift bridge for macOS system audio capture.
    #[cfg(target_os = "macos")]
    {
        use std::path::Path;
        use std::process::Command;

        let swift_file = "swift/AudioCapture.swift";
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let obj_path = format!("{out_dir}/AudioCapture.o");
        let lib_path = format!("{out_dir}/libaudiocapture.a");
        // Build for the app's minimum macOS, not the build machine's.
        let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("aarch64") => "arm64",
            _ => "x86_64",
        };
        println!("cargo:rerun-if-changed={swift_file}");

        let status = Command::new("swiftc")
            .args([
                "-c",
                "-parse-as-library",
                "-O",
                "-whole-module-optimization",
                "-target",
                &format!("{arch}-apple-macos13.0"),
                swift_file,
                "-o",
                &obj_path,
            ])
            .status()
            .expect("Failed to run swiftc");
        assert!(status.success(), "Swift compilation failed");

        let status = Command::new("ar")
            .args(["rcs", &lib_path, &obj_path])
            .status()
            .expect("Failed to run ar");
        assert!(status.success(), "Failed to create static library");

        println!("cargo:rustc-link-search=native={out_dir}");
        println!("cargo:rustc-link-lib=static=audiocapture");
        for framework in [
            "ScreenCaptureKit",
            "CoreMedia",
            "AVFoundation",
            "Foundation",
            "CoreGraphics",
            "CoreAudio",
            "AppKit",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }

        // Swift standard library and runtime.
        let toolchain_path = String::from_utf8(
            Command::new("xcrun")
                .args(["--toolchain", "default", "--find", "swift"])
                .output()
                .expect("Failed to find swift")
                .stdout,
        )
        .unwrap();
        if let Some(lib_dir) = Path::new(toolchain_path.trim())
            .parent()
            .and_then(Path::parent)
        {
            let swift_lib = lib_dir.join("lib/swift/macosx");
            if swift_lib.exists() {
                println!("cargo:rustc-link-search=native={}", swift_lib.display());
                println!("cargo:rustc-link-lib=dylib=swiftCore");
                println!("cargo:rustc-link-lib=dylib=swift_Concurrency");
                println!("cargo:rustc-link-lib=dylib=swiftFoundation");
                println!("cargo:rustc-link-lib=dylib=swiftDispatch");
            }
        }
        let xcode_swift_lib = "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx";
        if Path::new(xcode_swift_lib).exists() {
            println!("cargo:rustc-link-search=native={xcode_swift_lib}");
        }
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{xcode_swift_lib}");
    }

    tauri_build::build()
}
