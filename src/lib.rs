//! Opens the project, and the current file at the caret, in a VS Code-based editor.

use openidea_plugin::host::Command;
use openidea_plugin::{
    Error, Invocation, NotificationAction, NotificationLevel, PickItem, Plugin, Project, host,
    register_plugin,
};

const TITLE: &str = "Open in Other Editor";
const CUSTOM: &str = "custom-editor";

/// A supported editor. `program` is the name in its `process:` capability.
struct Editor {
    program: &'static str,
    label: &'static str,
}

/// Detection order: the first installed one is the automatic default.
const EDITORS: [Editor; 8] = [
    Editor {
        program: "qoder",
        label: "Qoder",
    },
    Editor {
        program: "code",
        label: "VS Code",
    },
    Editor {
        program: "cursor",
        label: "Cursor",
    },
    Editor {
        program: "windsurf",
        label: "Windsurf",
    },
    Editor {
        program: "trae",
        label: "Trae",
    },
    Editor {
        program: "codium",
        label: "VSCodium",
    },
    Editor {
        program: "antigravity",
        label: "Antigravity",
    },
    Editor {
        program: CUSTOM,
        label: "Custom editor",
    },
];

impl Editor {
    fn find(program: &str) -> Option<&'static Editor> {
        EDITORS.iter().find(|e| e.program == program)
    }

    fn name(&self) -> String {
        if self.program == CUSTOM
            && let Some(name) = host::setting_string("customName").filter(|n| !n.trim().is_empty())
        {
            return name.trim().to_owned();
        }
        self.label.to_owned()
    }

    /// Whether the approved program starts and is this product. The API can't tell which
    /// programs were found when the permissions were allowed, so ask the program: a missing or
    /// refused one fails at once, without starting anything.
    fn installed(&self, project: &Project) -> bool {
        let Ok(out) = host::run_command(
            &Command::new(self.program).arg("--help"),
            Some(project),
            None,
        ) else {
            return false;
        };
        // Qoder ships a `code` launcher too, which would pass for VS Code.
        let product = out
            .stdout
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or_default()
            .to_lowercase();
        out.status == Some(0)
            && (matches!(self.program, "qoder" | CUSTOM) || !product.contains("qoder"))
    }
}

#[derive(Default)]
pub struct Main {
    /// Installed editors, kept until the plugin is unloaded (idle, or a permission changed).
    installed: Option<Vec<&'static Editor>>,
}

impl Main {
    fn installed(&mut self, project: &Project) -> Vec<&'static Editor> {
        if let Some(found) = &self.installed {
            return found.clone();
        }
        let found: Vec<_> = EDITORS.iter().filter(|e| e.installed(project)).collect();
        // Nothing found isn't remembered: the user is about to fix that.
        if !found.is_empty() {
            self.installed = Some(found.clone());
        }
        found
    }

    fn default_editor(&mut self, project: &Project) -> Option<&'static Editor> {
        let chosen = host::setting_string("defaultEditor").and_then(|p| Editor::find(&p));
        chosen.or_else(|| self.installed(project).first().copied())
    }
}

impl Plugin for Main {
    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        _arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        match id {
            "show-settings" => return host::open_settings(None).map(|()| None),
            "show-permissions" => return host::open_permissions().map(|()| None),
            "open-default" | "open-choose" => {}
            _ => return Err(Error::NotFound(format!("command {id}"))),
        }
        let project = ctx.project().ok_or("no project is open")?;
        // Read before any dialog: the caret can move while one is open.
        let args = launch_args(ctx, &project)?;
        // A cold start can outlast a command's 5 seconds, and the IDE kills the whole process
        // tree at the deadline. An open task raises it to 60.
        let _task = host::begin_task("Opening in another editor", false);
        let editor = if id == "open-default" {
            self.default_editor(&project)
        } else {
            let found = self.installed(&project);
            if found.is_empty() {
                None
            } else {
                let items: Vec<_> = found
                    .iter()
                    .map(|e| PickItem::new(e.program, &e.name()))
                    .collect();
                let Some(key) = host::pick("Open in Editor", &items)? else {
                    return Ok(None);
                };
                Editor::find(&key)
            }
        };
        match editor {
            Some(editor) => launch(editor, &project, args)?,
            None => host::notify_with_actions(
                NotificationLevel::Warning,
                TITLE,
                "No VS Code-based editor was found. Allow one, or choose its executable, in the plugin's permissions.",
                &[NotificationAction::new("Permissions", "show-permissions")],
            )?,
        }
        Ok(None)
    }
}

/// `<root> --goto <file>:<line>:<column>`, which every VS Code fork's CLI understands.
fn launch_args(ctx: &Invocation, project: &Project) -> Result<Vec<String>, Error> {
    let root = project.root()?;
    let mut args = vec![native(&root)];
    let editor = ctx.editor();
    let selected = ctx.selected_paths().into_iter().next();
    let Some(path) = selected.or_else(|| editor.as_ref().map(|e| e.path())) else {
        return Ok(args);
    };
    // A virtual document (`jdt://…`) has no file, and a folder has no caret. The SDK doesn't
    // export `FileKind`, so a folder is what has the kind of the root.
    let folder = || {
        project
            .stat(&root)
            .is_ok_and(|r| project.stat(&path).is_ok_and(|s| s.kind == r.kind))
    };
    if !is_absolute(&path) || folder() {
        return Ok(args);
    }
    let caret = match editor.filter(|e| e.path() == path) {
        Some(e) => e.selections()?.first().map(|s| s.end),
        None => None,
    };
    let mut target = native(&path);
    if let Some(at) = caret {
        // 0-based here, 1-based there; both count columns in UTF-16.
        target += &format!(":{}:{}", at.line + 1, at.character + 1);
    }
    args.extend(["--goto".to_owned(), target]);
    Ok(args)
}

fn launch(editor: &Editor, project: &Project, args: Vec<String>) -> Result<(), Error> {
    let reason = match host::run_command(
        &Command::new(editor.program).args(args),
        Some(project),
        None,
    ) {
        Ok(out) if out.status == Some(0) => return Ok(()),
        Ok(out) => match out.stderr.trim() {
            "" => format!("it exited with {:?}", out.status),
            text => text.to_owned(),
        },
        Err(Error::Cancelled) => return Err(Error::Cancelled),
        Err(e) => e.to_string(),
    };
    host::notify_with_actions(
        NotificationLevel::Error,
        TITLE,
        &format!("Failed to launch {}: {reason}", editor.name()),
        &[
            NotificationAction::new("Permissions", "show-permissions"),
            NotificationAction::new("Settings", "show-settings"),
        ],
    )
}

fn has_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'/' | b'\\')
}

fn is_absolute(path: &str) -> bool {
    path.starts_with(['/', '\\']) || has_drive(path)
}

/// Windows paths with backslashes; others as they are.
fn native(path: &str) -> String {
    if has_drive(path) {
        path.replace('/', "\\")
    } else {
        path.to_owned()
    }
}

register_plugin!(Main);

#[cfg(test)]
mod tests;
