fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR")?);

    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .file_descriptor_set_path(out_dir.join("gateway_descriptor.bin"))
        .compile_protos(
            &["proto/gateway.proto", "proto/public_api.proto"],
            &["proto"],
        )?;

    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
    {
        let commit = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !commit.is_empty() {
            println!("cargo:rustc-env=GIT_COMMIT={}", commit);
        }
    }

    let now = chrono_lite_build_date();
    println!("cargo:rustc-env=BUILD_DATE={}", now);

    println!("cargo:rerun-if-changed=proto/");
    println!("cargo:rerun-if-changed=.git/HEAD");

    Ok(())
}

fn chrono_lite_build_date() -> String {
    if let Ok(output) = std::process::Command::new("date")
        .args(["+%Y-%m-%dT%H:%M:%S"])
        .output()
    {
        let date = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !date.is_empty() {
            return date;
        }
    }
    "unknown".to_string()
}
