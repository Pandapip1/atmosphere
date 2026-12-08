use std::{fs, path::PathBuf, process::Command};

#[test]
fn install_creates_missing_environment_dir() {
	let root = std::env::temp_dir().join(format!("atmosphere-install-{}", std::process::id()));
	let _ = fs::remove_dir_all(&root);
	let source: PathBuf = root.join("source").join("test_env");
	let data_home = root.join("data_home");
	fs::create_dir_all(&source).unwrap();
	fs::create_dir_all(&data_home).unwrap();
	fs::write(source.join("env.kdl"), "").unwrap();

	let output = Command::new(env!("CARGO_BIN_EXE_atmosphere"))
		.arg("install")
		.arg(&source)
		.env("XDG_DATA_HOME", &data_home)
		.output()
		.unwrap();

	let installed = data_home.join("xr_environments/test_env/env.kdl");
	let exists = installed.exists();
	let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
	let _ = fs::remove_dir_all(&root);
	assert!(output.status.success(), "install failed: {stderr}");
	assert!(exists, "environment was not installed");
}
