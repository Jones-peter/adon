use std::fs;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("USAGE:\n    adon new <directory>");
        return 0;
    }
    let Some(name) = args.first() else {
        eprintln!("error: missing project directory name\n  help: run `adon new myapp`");
        return 2;
    };

    let root = Path::new(name);
    if root.exists() {
        let non_empty = fs::read_dir(root).map(|mut it| it.next().is_some()).unwrap_or(true);
        if non_empty {
            eprintln!("error: directory `{}` already exists and is not empty", root.display());
            return 1;
        }
    }

    let app_name = root.file_name().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or("myapp");
    let app_id = format!(
        "dev.adon.{}",
        app_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect::<String>()
    );

    let files = [
        (
            "adon.toml",
            format!(
                "[app]\nname = '{app_name}'\nid = '{app_id}'\nversion = '0.1.0'\ntargets = ['android', 'ios', 'desktop', 'web']\n\n[permissions]\n\n[network]\nallow = []\n"
            ),
        ),
        (
            "screens/index.adon",
            format!(
                "<Screen title='{app_name}'>\n  <Column class='page'>\n    <Text id='heading' class='title'>Welcome to {app_name}</Text>\n    <Text id='counter' class='subtitle'>Count: {{count}}</Text>\n    <Button id='tap_btn' kind='primary' on_tap='increment'>Tap me</Button>\n  </Column>\n</Screen>\n"
            ),
        ),
        (
            "screens/index.py",
            "from adon import Screen, action, state\n\n\nclass Index(Screen):\n    count = state(0)\n\n    @action\n    def increment(self) -> None:\n        self.count += 1\n".to_owned(),
        ),
        (
            "styles/global.adon.css",
            ":root {\n  $primary: #4f46e5;\n  $surface: #ffffff;\n  $radius: 12;\n}\n\n.page {\n  padding: 24;\n  gap: 16;\n}\n\n.title {\n  font-size: 24;\n}\n\n.subtitle {\n  font-size: 16;\n}\n".to_owned(),
        ),
    ];

    for (rel, contents) in files {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("error: could not create `{}`: {err}", parent.display());
                return 1;
            }
        }
        if let Err(err) = fs::write(&full, contents) {
            eprintln!("error: could not write `{}`: {err}", full.display());
            return 1;
        }
    }

    println!("created adon app at `{}`\n  next: adon check {}", root.display(), root.display());
    0
}
