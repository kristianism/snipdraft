const CSS: &str = include_str!("../assets/snipdraft.css");

#[test]
fn reference_tokens_are_present_in_css_and_design_doc() {
    let design = include_str!("../DESIGN.md");
    let tokens = [
        "#202020", "#2b2b2b", "#333333", "#2a2a2a", "#252525", "#3d3d3d", "#2e2e2e", "#f2f2f2",
        "#b3b3b3", "#7a7a7a", "#4cc2ff", "#60cdff", "#d93025", "#b86e00", "#1e8e4f", "#1f6feb",
        "#9a4fd0",
    ];
    for token in tokens {
        assert!(CSS.contains(token), "CSS is missing {token}");
        assert!(design.contains(token), "DESIGN.md is missing {token}");
    }
}

#[test]
fn ocr_uses_floating_action_bar_without_sidebar() {
    assert!(CSS.contains("box.ocr-bar"));
    assert!(!CSS.contains("ocr-panel"));
    assert!(!CSS.contains("ocr-row"));
    assert!(include_str!("../DESIGN.md").contains("no sidebar"));
}

#[test]
fn titlebar_is_full_width_with_flush_outer_frame() {
    assert!(CSS.contains("window.snipdraft-window.solid-csd"));
    assert!(CSS.contains("windowhandle.snipdraft-titlebar"));
    assert!(CSS.contains("border-bottom: 1px solid #2e2e2e"));
    assert!(!CSS.contains("border-bottom: 1px solid #2b2b2b"));
}

#[test]
fn symbolic_action_icons_use_filled_paths_only() {
    let dir = std::path::Path::new("assets/icons/hicolor/scalable/actions");
    let mut count = 0;
    for entry in std::fs::read_dir(dir).expect("icon actions directory") {
        let path = entry.expect("icon entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("svg") {
            continue;
        }
        count += 1;
        let svg = std::fs::read_to_string(&path).expect("readable icon SVG");
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        assert!(
            !svg.contains("stroke"),
            "{name} uses strokes; use filled paths for GTK symbolic icon compatibility"
        );
        assert!(
            !svg.contains("fill=\"none\""),
            "{name} contains a fill=\"none\" path"
        );
        assert!(
            svg.contains("fill=\"#2e3436\""),
            "{name} must use the symbolic fill color"
        );
    }
    assert!(count >= 18, "expected the full symbolic action icon set");
}

#[test]
fn reference_icons_exist_for_every_new_toolbar_control() {
    for path in [
        "assets/icons/hicolor/scalable/actions/snipdraft-new-symbolic.svg",
        "assets/icons/hicolor/scalable/actions/snipdraft-snip-symbolic.svg",
        "assets/icons/hicolor/scalable/actions/snipdraft-more-symbolic.svg",
        "assets/icons/hicolor/scalable/actions/snipdraft-color-symbolic.svg",
        "assets/icons/hicolor/scalable/actions/snipdraft-ellipse-symbolic.svg",
        "assets/icons/hicolor/scalable/actions/snipdraft-line-symbolic.svg",
        "assets/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg",
    ] {
        assert!(std::path::Path::new(path).is_file(), "missing {path}");
    }
}
