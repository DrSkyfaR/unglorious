use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

/// Read from every file, so exactly one of each may exist.
const SINGLETONS: [&str; 3] = ["Store.qml", "Texts.qml", "Theme.qml"];

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("set by cargo"));
    let tools = Tools::find();
    let mut resources = Vec::new();

    for shader in files("shaders", "frag") {
        let name = format!("{}.qsb", file_name(&shader));
        let target = out.join(&name);
        // Shaders are compiled here and not checked in: Qt cannot load files
        // made by the tool of a newer version.
        tools.run(
            "qsb",
            &[
                "--qt6",
                "-o",
                target.to_str().expect("a path of cargo"),
                shader.to_str().expect("our own file name"),
            ],
        );
        resources.push((target, format!("qml/shaders/{name}")));
    }
    // `qml_*.ts` is kept by lupdate, `catalog_*.ts` has the texts of the Rust code.
    for language in ["de", "en"] {
        let name = format!("qml_{language}.qm");
        let target = out.join(&name);
        let texts = files("i18n", "ts").into_iter();
        let texts = texts.filter(|path| file_name(path).ends_with(&format!("_{language}.ts")));
        let texts: Vec<String> = texts.map(|path| path.display().to_string()).collect();
        let mut arguments = vec!["-silent", "-nounfinished"];
        arguments.extend(texts.iter().map(String::as_str));
        arguments.extend(["-qm", target.to_str().expect("a path of cargo")]);
        tools.run("lrelease", &arguments);
        resources.push((target, format!("qml/i18n/{name}")));
    }
    for font in ["IBMPlexSans.ttf", "OpenGorton-Bold.otf"] {
        resources.push((Path::new("fonts").join(font), format!("qml/fonts/{font}")));
    }
    let icon = Path::new("../../packaging/icons/unglorious.svg");
    resources.push((icon.into(), "qml/images/icon.svg".into()));
    // Not the made files: they are newer than this run and would start it again.
    for source in ["shaders", "i18n", "qml", "fonts", "../../packaging/icons"] {
        println!("cargo::rerun-if-changed={source}");
    }

    let qml = files("qml", "qml").into_iter().map(|path| {
        let singleton = SINGLETONS.contains(&file_name(&path).as_str());
        QmlFile::from(path).singleton(singleton)
    });
    let module = QmlModule::new("Unglorious")
        .qml_files(qml)
        .qml_files(files("qml", "js"));
    // The builder has no way to rename a file, a resource list does.
    let list = out.join("resources.qrc");
    let entry = |(path, alias): &(PathBuf, String)| {
        let path = fs::canonicalize(path).expect("it was just made or is part of the project");
        format!("<file alias=\"{alias}\">{}</file>\n", path.display())
    };
    let entries: String = resources.iter().map(entry).collect();
    let text =
        format!("<RCC><qresource prefix=\"/qt/qml/Unglorious\">\n{entries}</qresource></RCC>\n");
    fs::write(&list, text).expect("cargo has made this directory");
    let made = resources.iter().map(|(path, _)| path);
    for path in made.filter(|path| path.starts_with(&out)).chain([&list]) {
        make_old(path);
    }
    CxxQtBuilder::new_qml_module(module)
        .qt_module("DBus")
        .qt_module("Quick")
        .files(["src/session.rs"])
        .cpp_files(["src/desktop.h", "src/desktop.cpp", "src/signals.cpp"])
        .qrc(list)
        .build();
}

/// The builder tells cargo to watch all resources. Files made in this run would be
/// newer than its start, and everything would be built again each time.
fn make_old(path: &Path) {
    let file = fs::File::options().write(true).open(path);
    let done = file.and_then(|file| file.set_modified(SystemTime::UNIX_EPOCH));
    done.expect("it was just made");
}

fn files(directory: &str, extension: &str) -> Vec<PathBuf> {
    let entries = fs::read_dir(directory).expect("a directory of this crate");
    let mut files: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == extension));
    files.sort();
    files
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().expect("it is a file");
    name.to_string_lossy().into_owned()
}

/// Programs of the Qt installation that is built against.
struct Tools(Vec<PathBuf>);

impl Tools {
    fn find() -> Self {
        println!("cargo::rerun-if-env-changed=QMAKE");
        let own = env::var("QMAKE").ok();
        let candidates = own.iter().map(String::as_str).chain(["qmake6", "qmake"]);
        for qmake in candidates {
            let query = |name| {
                let output = Command::new(qmake).args(["-query", name]).output().ok()?;
                let text = String::from_utf8(output.stdout).ok()?;
                output.status.success().then(|| text.trim().into())
            };
            let is_qt6 =
                query("QT_VERSION").is_some_and(|v: PathBuf| v.to_string_lossy().starts_with("6."));
            if is_qt6 {
                return Self(
                    ["QT_HOST_BINS", "QT_HOST_LIBEXECS"]
                        .into_iter()
                        .filter_map(query)
                        .collect(),
                );
            }
        }
        panic!("qmake6 was not found. Install the development files of Qt 6.8 or newer.");
    }

    fn run(&self, name: &str, arguments: &[&str]) {
        let program = self.0.iter().map(|d| d.join(name)).find(|p| p.exists());
        let program = program.unwrap_or_else(|| {
            panic!(
                "'{name}' was not found in {:?}. qsb belongs to Qt Shader Tools, lrelease to Qt \
                 Tools (Linguist).",
                self.0
            )
        });
        let output = Command::new(&program).args(arguments).output();
        let output = output.unwrap_or_else(|error| panic!("{}: {error}", program.display()));
        assert!(
            output.status.success(),
            "{name} {arguments:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
