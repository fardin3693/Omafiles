//! GPUI tests: opening a multi-selection hands the files to the shell in one call (#747), and
//! the pure grouping behind it.

use super::*;
use crate::shell::{open_groups, runs_itself};

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// The file type's handler, by extension, as the stand-in for the Shell's program lookup.
fn by_extension(path: &Path) -> Option<String> {
    Some(path.extension()?.to_string_lossy().to_lowercase())
}

#[test]
fn files_with_one_program_in_one_folder_form_one_group() {
    let groups = open_groups(
        &paths(&["C:/v/a.mp4", "C:/v/b.MP4", "C:/v/c.mp4"]),
        by_extension,
    );
    assert_eq!(
        groups,
        [paths(&["C:/v/a.mp4", "C:/v/b.MP4", "C:/v/c.mp4"])]
    );
}

#[test]
fn different_programs_make_different_groups_in_first_seen_order() {
    let groups = open_groups(
        &paths(&[
            "C:/v/a.mp4",
            "C:/v/doc.pdf",
            "C:/v/b.mp4",
            "C:/v/other.pdf",
        ]),
        by_extension,
    );
    assert_eq!(
        groups,
        [
            paths(&["C:/v/a.mp4", "C:/v/b.mp4"]),
            paths(&["C:/v/doc.pdf", "C:/v/other.pdf"]),
        ]
    );
}

#[test]
fn files_in_different_folders_are_not_grouped() {
    let groups = open_groups(&paths(&["C:/v/a.mp4", "C:/w/b.mp4"]), by_extension);
    assert_eq!(groups, [paths(&["C:/v/a.mp4"]), paths(&["C:/w/b.mp4"])]);
}

#[test]
fn files_without_a_program_open_alone() {
    let groups = open_groups(
        &paths(&["C:/v/a", "C:/v/b", "C:/v/c.mp4", "C:/v/d.mp4"]),
        by_extension,
    );
    assert_eq!(
        groups,
        [
            paths(&["C:/v/a"]),
            paths(&["C:/v/b"]),
            paths(&["C:/v/c.mp4", "C:/v/d.mp4"]),
        ]
    );
}

#[test]
fn nothing_gives_no_groups() {
    assert!(open_groups(&[], by_extension).is_empty());
}

#[test]
fn programs_and_shortcuts_are_never_opened_together() {
    for name in [
        "C:/a/x.exe",
        "C:/a/x.BAT",
        "C:/a/x.lnk",
        "C:/a/x.msi",
        "C:/a/x.ps1",
        "C:/a/noextension",
    ] {
        assert!(runs_itself(Path::new(name)), "{name}");
    }
    for name in ["C:/a/x.mp4", "C:/a/x.pdf", "C:/a/x.txt", "C:/a/x.jpg"] {
        assert!(!runs_itself(Path::new(name)), "{name}");
    }
}

fn three_videos() -> (Arc<FakeFs>, Arc<FakeShell>) {
    let fs = FakeFs::new();
    fs.insert_dir(
        "C:/v",
        vec![file("a.mp4", 1), file("b.mp4", 1), file("c.mp4", 1)],
    );
    (fs, Arc::new(FakeShell::default()))
}

fn select_three(view: &Entity<Explorer>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| {
        v.selection
            .select_names(["a.mp4".into(), "b.mp4".into(), "c.mp4".into()]);
        cx.notify();
    });
}

fn the_one_call() -> Vec<PathBuf> {
    paths(&["C:/v/a.mp4", "C:/v/b.mp4", "C:/v/c.mp4"])
}

/// Menu > Open on three selected files: one call to the shell with all three.
#[gpui::test]
fn menu_open_hands_all_selected_files_over_at_once(cx: &mut TestAppContext) {
    let (fs, shell) = three_videos();
    let (view, cx) = setup(cx, fs, Arc::clone(&shell), "C:/v");
    wait_until(cx, &view, "load", loaded("C:/v"));
    select_three(&view, cx);

    right_click(&view, cx, Some(0));
    run_command(&view, cx, MenuCommand::Open);
    wait_shell_in(cx, "opened", || !shell.opened_batches.lock().is_empty());
    assert_eq!(*shell.opened_batches.lock(), [the_one_call()]);
}

/// Enter on three selected files does the same.
#[gpui::test]
fn enter_opens_all_selected_files_at_once(cx: &mut TestAppContext) {
    let (fs, shell) = three_videos();
    let (view, cx) = setup(cx, fs, Arc::clone(&shell), "C:/v");
    wait_until(cx, &view, "load", loaded("C:/v"));
    select_three(&view, cx);

    cx.simulate_keystrokes("enter");
    wait_shell_in(cx, "opened", || !shell.opened_batches.lock().is_empty());
    assert_eq!(*shell.opened_batches.lock(), [the_one_call()]);
}

/// One file keeps the way it always opened: `open`, with the view's order, no batch.
#[gpui::test]
fn one_file_still_opens_on_its_own(cx: &mut TestAppContext) {
    let (fs, shell) = three_videos();
    let (view, cx) = setup(cx, fs, Arc::clone(&shell), "C:/v");
    wait_until(cx, &view, "load", loaded("C:/v"));

    cx.simulate_keystrokes("down enter");
    wait_shell_in(cx, "opened", || !shell.opened.lock().is_empty());
    assert_eq!(shell.opened.lock().len(), 1);
    assert!(shell.opened_batches.lock().is_empty());
}
