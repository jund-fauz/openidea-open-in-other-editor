use super::*;
use openidea_plugin::ProcessOutput;
use openidea_plugin::mock::MockHost;

fn ok(stdout: &str) -> Result<ProcessOutput, Error> {
    Ok(ProcessOutput {
        status: Some(0),
        stdout: stdout.into(),
        stderr: String::new(),
    })
}

fn host_at(root: &str) -> MockHost {
    let mut caps = vec!["project.read".to_owned(), "editor.read".to_owned()];
    caps.extend(EDITORS.iter().map(|e| format!("process:{}", e.program)));
    let host =
        MockHost::install().with_capabilities(&caps.iter().map(String::as_str).collect::<Vec<_>>());
    host.set_project_root(Some(root));
    host.set_declared_commands(&[
        "open-default",
        "open-choose",
        "show-settings",
        "show-permissions",
    ]);
    host
}

fn install(host: &MockHost, program: &str, product: &'static str) {
    host.on_process(program, move |_, _| {
        ok(&format!("{product} 1.0.0\n\nUsage: …"))
    });
}

/// `(program, args)` of the launches, without the `--help` probes.
fn launches(host: &MockHost) -> Vec<(String, Vec<String>)> {
    let runs = host.process_runs().into_iter();
    runs.filter(|r| r.args != ["--help"])
        .map(|r| (r.program, r.args))
        .collect()
}

fn run(host: &MockHost, id: &str) {
    assert_eq!(
        Main::default()
            .run_command(id, &host.invocation(), None)
            .unwrap(),
        None
    );
}

#[test]
fn opens_file_at_caret_in_first_installed_editor() {
    let host = host_at("/p");
    install(&host, "cursor", "Cursor");
    install(&host, "trae", "Trae");
    host.open_editor("/p/a.rs", "rust", "one\ntwo\n", &[(1, 0, 1, 2)]);
    run(&host, "open-default");
    let args = ["/p", "--goto", "/p/a.rs:2:3"].map(String::from).to_vec();
    assert_eq!(launches(&host), [("cursor".into(), args)]);
}

#[test]
fn configured_default_wins_without_probing() {
    let host = host_at("/p");
    install(&host, "qoder", "Qoder");
    install(&host, "trae", "Trae");
    host.set_setting("defaultEditor", "\"trae\"");
    run(&host, "open-default");
    assert_eq!(host.process_runs().len(), 1);
    assert_eq!(launches(&host), [("trae".into(), vec!["/p".into()])]);
}

#[test]
fn qoders_code_launcher_is_not_vs_code() {
    let host = host_at("/p");
    install(&host, "code", "Qoder");
    run(&host, "open-default");
    assert!(launches(&host).is_empty());
    assert!(
        host.notifications()[0]
            .body
            .starts_with("No VS Code-based editor")
    );
}

#[test]
fn chooser_opens_the_picked_editor_and_can_be_dismissed() {
    let host = host_at("/p");
    install(&host, "qoder", "Qoder");
    install(&host, "code", "Visual Studio Code");
    host.answer_next_prompt(Some(&["code"]));
    run(&host, "open-choose");
    assert_eq!(launches(&host), [("code".into(), vec!["/p".into()])]);
    host.answer_next_prompt(None);
    run(&host, "open-choose");
    assert_eq!(launches(&host).len(), 1);
}

#[test]
fn selected_file_beats_the_focused_editor() {
    let host = host_at("/p");
    install(&host, "qoder", "Qoder");
    host.add_file("/p/b.rs", "");
    host.open_editor("/p/a.rs", "rust", "one", &[(0, 1, 0, 1)]);
    host.select_paths(&["/p/b.rs"]);
    run(&host, "open-default");
    assert_eq!(launches(&host)[0].1, ["/p", "--goto", "/p/b.rs"]);
}

#[test]
fn folders_and_virtual_documents_open_only_the_project() {
    let host = host_at("/p");
    install(&host, "qoder", "Qoder");
    host.add_dir("/p/src");
    host.select_paths(&["/p/src"]);
    run(&host, "open-default");
    host.select_paths(&[]);
    host.open_editor("jdt://contents/A.class", "java", "", &[(0, 0, 0, 0)]);
    run(&host, "open-default");
    assert!(launches(&host).iter().all(|(_, args)| args == &["/p"]));
}

#[test]
fn failures_are_reported() {
    let host = host_at("/p");
    host.set_setting("defaultEditor", "\"qoder\"");
    host.on_process("qoder", |_, _| {
        Ok(ProcessOutput {
            status: Some(1),
            stdout: "".into(),
            stderr: "boom\n".into(),
        })
    });
    run(&host, "open-default");
    assert_eq!(host.notifications()[0].body, "Failed to launch Qoder: boom");
}

#[test]
fn custom_editor_uses_its_name() {
    let host = host_at("/p");
    host.set_setting("defaultEditor", "\"custom-editor\"");
    host.set_setting("customName", "\"Kiro\"");
    run(&host, "open-default");
    assert!(
        host.notifications()[0]
            .body
            .starts_with("Failed to launch Kiro: ")
    );
}

#[test]
fn windows_paths_use_backslashes() {
    assert_eq!(native("D:/a b/c.rs"), r"D:\a b\c.rs");
    assert_eq!(native("/home/a"), "/home/a");
    assert!(is_absolute(r"\\server\share\a") && is_absolute("D:/a") && !is_absolute("jdt://a"));
}

#[test]
fn refused_editors_are_skipped() {
    let host = host_at("/p").with_capabilities(&["project.read", "editor.read", "process:trae"]);
    install(&host, "qoder", "Qoder");
    install(&host, "trae", "Trae");
    run(&host, "open-default");
    assert_eq!(launches(&host), [("trae".into(), vec!["/p".into()])]);
}
