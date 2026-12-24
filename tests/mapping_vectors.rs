//! Replays what the mapping classes answered in PHP 8.4.27
//! (`oracle/recorders/mapping.php`, `scripts/record.sh mapping`): class
//! names with a leading backslash or another case, a failed write to a
//! proxy, and drawn calls of the file locators, `FileDriver` and
//! `MappingDriverChain`.
//!
//! The files of the recording are written to a temporary directory
//! (`ROOT` in the recording).
//!
//! Upstream: none

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::reflection::RawProperties;
use php2rs_doctrine_persistence::mapping::driver::{
    ClassLocator, DefaultFileLocator, FileClassLocator, FileDriver, FileDriverImpl, FileLocator,
    MappingDriver, MappingDriverChain, StaticPHPDriver, StaticPHPDriverPaths, SymfonyFileLocator,
};
use php2rs_doctrine_persistence::mapping::{
    ClassMetadata, ReflectionService, RuntimeReflectionService,
};
use php2rs_doctrine_persistence::php_reflection::{
    self, ClassInfo, MethodInfo, PropertyInfo, ReflectionObject, Visibility, register_class,
    register_reflection_object,
};
use php2rs_doctrine_persistence::reflection::{
    RuntimeReflectionProperty, TypedNoDefaultReflectionProperty,
};
use php2rs_doctrine_persistence::{Proxy, proxy};
use serde_json::{Value as Json, json};

use crate::common::{self, FixtureObject, FixtureProperty, StubClassMetadata};

static DATA: LazyLock<Json> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/mapping.json")).unwrap());

/// The temporary directory with the files of the recording.
static ROOT: LazyLock<String> = LazyLock::new(|| {
    let root = format!("{}/mapping", env!("CARGO_TARGET_TMPDIR").replace('\\', "/"));
    for (file, content) in DATA["files"].as_object().unwrap() {
        let path = format!("{root}/{file}");
        fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
        fs::write(path, text(content)).unwrap();
    }
    root
});

fn text(json: &Json) -> &str {
    json.as_str().unwrap()
}

fn list(json: &Json) -> &[Json] {
    json.as_array().unwrap()
}

/// A recorded path, below the temporary directory.
fn path(json: &Json) -> String {
    text(json).replacen("ROOT", &ROOT, 1)
}

fn paths(json: &Json) -> Vec<String> {
    list(json).iter().map(path).collect()
}

/// `text` as the recording has it: `ROOT` for the temporary directory, and
/// `/` in a path below it.
fn masked(text: &str) -> String {
    let masked = text.replace(ROOT.as_str(), "ROOT");
    if masked.starts_with("ROOT") {
        masked.replace('\\', "/")
    } else {
        masked
    }
}

fn masked_list(texts: &[String]) -> Json {
    texts.iter().map(|text| masked(text)).collect()
}

fn sorted(mut texts: Vec<String>) -> Vec<String> {
    texts.sort();
    texts
}

/// `result()` of the recorder.
fn result(result: Result<impl Into<Json>, Thrown>) -> Json {
    match result {
        Ok(value) => json!({ "value": value.into() }),
        Err(thrown) => {
            let message = String::from_utf8_lossy(thrown.message.as_bytes());
            json!({ "throws": [thrown.class, masked(&message), thrown.code] })
        }
    }
}

fn register() {
    common::register_fixtures();
    register_class(ClassInfo::interface("App\\Contract"));
    register_class(ClassInfo::trait_("App\\Shared"));
    register_class(ClassInfo::enumeration("App\\Level", Vec::new()));
    register_class(
        ClassInfo::class("App\\Base")
            .property(
                PropertyInfo::typed("title", "string", false).default_value(Value::from("base")),
            )
            .property(
                PropertyInfo::typed("hidden", "string", false)
                    .private()
                    .default_value(Value::from("base hidden")),
            )
            .property(PropertyInfo::typed("count", "int", false).protected())
            .method(MethodInfo::new("guarded").visibility(Visibility::Protected))
            .load_metadata(Arc::new(|_: &dyn ClassMetadata| Ok(()))),
    );
    register_class(
        ClassInfo::class("App\\Child")
            .extends("App\\Base")
            .implements("App\\Contract")
            .property(PropertyInfo::typed("size", "int", false))
            .property(
                PropertyInfo::typed("secret", "string", false)
                    .private()
                    .default_value(Value::from("child secret")),
            ),
    );
    register_class(ClassInfo::class("App\\Plain").method(MethodInfo::new("loadMetadata")));
    register_class(
        ClassInfo::class(LazyProxy::CLASS)
            .implements(proxy::CLASS)
            .property(PropertyInfo::typed("number", "int", false).default_value(Value::Int(1))),
    );
    register_reflection_object::<LazyProxy>();
}

/// `new App\Child()`.
fn new_child() -> FixtureObject {
    FixtureObject::new(
        "App\\Child",
        vec![
            FixtureProperty::typed("title", Some(Value::from("base"))),
            FixtureProperty::typed("count", None).protected(),
            FixtureProperty::typed("size", None),
            FixtureProperty::typed("secret", Some(Value::from("child secret"))).private(),
        ],
    )
}

fn accessible_property(name: &str, property: &str) -> Result<Json, Thrown> {
    let accessor = RuntimeReflectionService::accessible_property(name, property)?;
    let class = if accessor
        .downcast_ref::<TypedNoDefaultReflectionProperty>()
        .is_some()
    {
        TypedNoDefaultReflectionProperty::CLASS
    } else {
        RuntimeReflectionProperty::CLASS
    };
    let value = accessor.get_value(&new_child())?;
    let value = value
        .as_string()
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
    Ok(json!([class, accessor.reflection().class(), value]))
}

#[test]
fn names_of_classes() {
    register();
    let service = RuntimeReflectionService::new();
    let driver = StaticPHPDriver::new(StaticPHPDriverPaths::Paths(Vec::new()));
    let metadata = StubClassMetadata::new();
    let recorded = list(&DATA["names"]);
    assert_eq!(recorded.len(), 51);
    for expected in recorded {
        let name = text(&expected["name"]);
        let properties: Json = if name.is_empty() {
            json!([])
        } else {
            ["title", "count", "size", "secret", "nope"]
                .map(|property| result(accessible_property(name, property)))
                .into_iter()
                .collect()
        };
        let is_a = [
            "App\\Base",
            "\\App\\Base",
            "\\\\App\\Base",
            "app\\contract",
            "\\APP\\CONTRACT",
        ]
        .map(|parent| php_reflection::is_a(name, parent));
        let method_exists = ["loadMetadata", "GUARDED", "nope"]
            .map(|method| php_reflection::method_exists(name, method));
        let public = ["loadMetadata", "LOADMETADATA", "guarded", "nope"]
            .map(|method| service.has_public_method(name, method));
        let actual = json!({
            "name": name,
            "exists": [
                php_reflection::class_exists(name),
                php_reflection::interface_exists(name),
                php_reflection::trait_exists(name),
                php_reflection::enum_exists(name),
            ],
            "is_a": is_a,
            "method_exists": method_exists,
            "parents": result(service.get_parent_classes(name)),
            "short": result(service.get_class_short_name(name)),
            "namespace": result(service.get_class_namespace(name)),
            "class": result(service.get_class(name).map(|class| class.get_name().to_owned())),
            "public": public,
            "transient": driver.is_transient(name).unwrap(),
            "load": result(driver.load_metadata_for_class(name, &*metadata).map(|()| Json::Null)),
            "properties": properties,
        });
        assert_eq!(*expected, actual, "{name}");
    }
}

/// A proxy with `public int $number = 1`.
#[derive(Debug)]
struct LazyProxy {
    number: Mutex<Value>,
    initialized: AtomicBool,
}

impl LazyProxy {
    const CLASS: &str = "App\\LazyProxy";
}

impl PhpObject for LazyProxy {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        properties.insert(Key::from("number"), self.number.lock().unwrap().clone());
        properties
    }
}

impl Proxy for LazyProxy {
    fn load(&self) -> Result<(), Thrown> {
        Ok(())
    }

    fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    fn set_initialized(&self, initialized: bool) -> Option<()> {
        self.initialized.store(initialized, Ordering::SeqCst);
        Some(())
    }
}

impl RawProperties for LazyProxy {
    fn raw_property(&self, name: &str) -> Option<Result<Value, Thrown>> {
        (name == "number").then(|| Ok(self.number.lock().unwrap().clone()))
    }
}

impl ReflectionObject for LazyProxy {
    fn set_raw_property(&self, name: &str, value: Value) -> Option<Result<(), Thrown>> {
        (name == "number").then(|| {
            if !matches!(value, Value::Int(_)) {
                return Err(Thrown::new(
                    "TypeError",
                    "Cannot assign string to property App\\LazyProxy::$number of type int",
                    0,
                ));
            }
            *self.number.lock().unwrap() = value;
            Ok(())
        })
    }

    fn unset_raw_property(&self, _name: &str) -> Option<Result<(), Thrown>> {
        None
    }

    fn as_proxy(&self) -> Option<&dyn Proxy> {
        Some(self)
    }
}

#[test]
fn a_failed_write_leaves_the_proxy_initialized() {
    register();
    let proxy = LazyProxy {
        number: Mutex::new(Value::Int(1)),
        initialized: AtomicBool::new(false),
    };
    let property = RuntimeReflectionProperty::new(LazyProxy::CLASS, "number").unwrap();
    let write = |value| result(property.set_value(&proxy, value).map(|()| Json::Null));

    let good = write(Value::Int(2));
    let after_good = proxy.is_initialized();
    let bad = write(Value::from("text"));
    let after_bad = proxy.is_initialized();
    assert_eq!(
        DATA["write"],
        json!({ "good": good, "after_good": after_good, "bad": bad, "after_bad": after_bad })
    );
}

/// The `fileExists()` and `findMappingFile()` calls of one run.
fn assert_calls(locator: &dyn FileLocator, calls: &Json, run: usize) {
    for call in list(calls) {
        let class = text(&call[0]);
        let actual = json!([
            class,
            locator.file_exists(class),
            result(locator.find_mapping_file(class).map(|file| masked(&file))),
        ]);
        assert_eq!(*call, actual, "run {run}");
    }
}

#[test]
fn default_file_locator() {
    for (run, recorded) in list(&DATA["default_file_locator"]).iter().enumerate() {
        let mut locator =
            DefaultFileLocator::new(paths(&recorded["paths"]), recorded["extension"].as_str());
        locator.add_paths(paths(&recorded["added"]));
        assert_eq!(
            recorded["get_paths"],
            masked_list(&locator.get_paths()),
            "run {run}"
        );
        assert_calls(&locator, &recorded["calls"], run);
        assert_eq!(
            recorded["all"],
            result(
                locator
                    .get_all_class_names(text(&recorded["global"]))
                    .map(sorted)
            ),
            "run {run}"
        );
    }
}

#[test]
fn symfony_file_locator() {
    fn prefixes(json: &Json) -> Vec<(String, String)> {
        list(json)
            .iter()
            .map(|pair| (path(&pair[0]), text(&pair[1]).to_owned()))
            .collect()
    }

    for (run, recorded) in list(&DATA["symfony_file_locator"]).iter().enumerate() {
        let mut locator = SymfonyFileLocator::new(
            prefixes(&recorded["prefixes"]),
            recorded["extension"].as_str(),
            text(&recorded["separator"]),
        )
        .unwrap();
        locator.add_namespace_prefixes(prefixes(&recorded["added"]));
        assert_eq!(
            recorded["get_paths"],
            masked_list(&locator.get_paths()),
            "run {run}"
        );
        assert_eq!(
            prefixes(&recorded["get_prefixes"]),
            locator.get_namespace_prefixes(),
            "run {run}"
        );
        assert_calls(&locator, &recorded["calls"], run);
        // null finds the same as ''
        let global = recorded["global"].as_str().unwrap_or_default();
        assert_eq!(
            recorded["all"],
            result(locator.get_all_class_names(global).map(sorted)),
            "run {run}"
        );
    }
}

/// The files a `FileClassLocator` takes, seen through one class declared
/// in each file.
#[test]
fn file_class_locator_directories() {
    for file in DATA["files"].as_object().unwrap().keys() {
        let real = fs::canonicalize(format!("{}/{file}", *ROOT)).unwrap();
        register_class(ClassInfo::class(format!("Recorded\\ROOT/{file}")).file(real));
    }
    for (run, recorded) in list(&DATA["directories"]).iter().enumerate() {
        let actual = FileClassLocator::create_from_directories(
            &paths(&recorded["directories"]),
            &paths(&recorded["excluded"]),
            text(&recorded["extension"]),
        )
        .and_then(|locator| locator.get_class_names());
        let actual = actual.map(|names| {
            sorted(
                names
                    .iter()
                    .map(|name| name.replace("Recorded\\", ""))
                    .collect(),
            )
        });
        let mut expected = recorded["files"].clone();
        if let Some(files) = expected.get_mut("value").and_then(Json::as_array_mut) {
            // Two directories can give one file twice.
            files.dedup();
        }
        assert_eq!(expected, result(actual), "run {run}");
    }
}

/// Mapping files are lists of class names; `!` in one throws. An element
/// is the file that names the class.
#[derive(Default)]
struct ListFiles {
    loaded: Mutex<Vec<String>>,
}

impl FileDriverImpl for ListFiles {
    type Element = String;

    fn load_mapping_file(&self, file: &str) -> Result<Vec<(String, String)>, Thrown> {
        self.loaded.lock().unwrap().push(file.to_owned());
        let content = fs::read_to_string(file).unwrap();
        if content.trim() == "!" {
            return Err(Thrown::new("RuntimeException", "broken file", 0));
        }
        Ok(content
            .lines()
            .map(|line| (line.to_owned(), masked(file)))
            .collect())
    }

    fn load_metadata_for_class(
        &self,
        _driver: &FileDriver<Self>,
        _class_name: &str,
        _metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        Ok(())
    }
}

#[test]
fn file_driver() {
    for (run, recorded) in list(&DATA["file_driver"]).iter().enumerate() {
        let driver = FileDriver::new(
            ListFiles::default(),
            paths(&recorded["paths"]),
            recorded["extension"].as_str(),
        );
        driver.set_global_basename(text(&recorded["global"]));
        for (i, call) in list(&recorded["calls"]).iter().enumerate() {
            let class = call[1].as_str().unwrap_or_default();
            let actual = match text(&call[0]) {
                "getElement" => result(driver.get_element(class)),
                "isTransient" => result(driver.is_transient(class)),
                _ => result(driver.get_all_class_names().map(sorted)),
            };
            assert_eq!(call[2], actual, "run {run}, call {i}: {} {class}", call[0]);
        }
        let loaded = driver.inner().loaded.lock().unwrap().clone();
        assert_eq!(recorded["loaded"], masked_list(&loaded), "run {run}");
    }
}

/// A driver with a list of classes, which logs its calls.
struct NamedDriver {
    name: String,
    classes: Vec<String>,
    log: Arc<Mutex<Vec<String>>>,
}

impl NamedDriver {
    fn log(&self, call: &str) {
        let line = format!("{} {call}", self.name);
        self.log.lock().unwrap().push(line);
    }
}

impl MappingDriver for NamedDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        _metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        self.log(&format!("loads {class_name}"));
        Ok(())
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.log("lists");
        Ok(self.classes.clone())
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        self.log(&format!("transient {class_name}"));
        Ok(!self.classes.iter().any(|class| class == class_name))
    }
}

#[test]
fn mapping_driver_chain() {
    let metadata = StubClassMetadata::new();
    for (run, recorded) in list(&DATA["chain"]).iter().enumerate() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let pool: Vec<Arc<dyn MappingDriver>> = list(&recorded["lists"])
            .iter()
            .enumerate()
            .map(|(i, classes)| {
                let classes = list(classes).iter().map(|c| text(c).to_owned()).collect();
                Arc::new(NamedDriver {
                    name: format!("d{i}"),
                    classes,
                    log: Arc::clone(&log),
                }) as Arc<dyn MappingDriver>
            })
            .collect();
        let driver = |json: &Json| {
            let index = usize::try_from(json.as_u64().unwrap()).unwrap();
            Arc::clone(&pool[index])
        };
        let chain = MappingDriverChain::new();
        for added in list(&recorded["added"]) {
            chain.add_driver(driver(&added[0]), text(&added[1]));
        }
        if !recorded["default"].is_null() {
            chain.set_default_driver(driver(&recorded["default"]));
        }

        let drivers: Json = chain
            .get_drivers()
            .iter()
            .map(|(namespace, driver)| {
                let index = pool.iter().position(|d| common::same(d, driver)).unwrap();
                json!([namespace, format!("d{index}")])
            })
            .collect();
        assert_eq!(recorded["drivers"], drivers, "run {run}");

        for call in list(&recorded["calls"]) {
            let class = text(&call[1]);
            let actual = match text(&call[0]) {
                "getAllClassNames" => result(chain.get_all_class_names()),
                "isTransient" => result(chain.is_transient(class)),
                _ => result(
                    chain
                        .load_metadata_for_class(class, &*metadata)
                        .map(|()| Json::Null),
                ),
            };
            assert_eq!(call[2], actual, "run {run}: {} {class}", call[0]);
        }
        assert_eq!(recorded["log"], json!(*log.lock().unwrap()), "run {run}");
    }
}
