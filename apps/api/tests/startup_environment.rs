use std::process::Command;

#[test]
fn unimplemented_or_missing_environments_fail_before_startup() {
    let executable = env!("CARGO_BIN_EXE_saas-api");
    for environment in [None, Some("staging"), Some("production"), Some("invalid")] {
        let mut command = Command::new(executable);
        command.env_remove("APP_ENV");
        if let Some(environment) = environment {
            command.env("APP_ENV", environment);
        }
        let output = command.output().unwrap();
        assert!(!output.status.success());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("listening on"));
    }
}
