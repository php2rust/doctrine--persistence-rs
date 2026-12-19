# Doctrine Persistence

Private workspace crate: a port of `doctrine/persistence` 4.2.1
(`d8293831`). MIT; Doctrine source, tests and the test fixtures under
`tests/data/Mapping/` copyright the Doctrine Project. Unofficial, not
affiliated with or endorsed by Doctrine.

```rust
use php2rust_doctrine_persistence::mapping::driver::{MappingDriver, MappingDriverChain};
use php2rust_doctrine_persistence::mapping::{ReflectionService, RuntimeReflectionService};
use php2rust_doctrine_persistence::php_reflection::{ClassInfo, register_class};

register_class(ClassInfo::class("App\\Entity\\Base"));
register_class(ClassInfo::class("App\\Entity\\User").extends("App\\Entity\\Base"));

let reflection = RuntimeReflectionService::new();
assert_eq!(
    reflection.get_parent_classes("App\\Entity\\User").unwrap(),
    ["App\\Entity\\Base"]
);
assert!(MappingDriverChain::new().is_transient("App\\Entity\\User").unwrap());
```

PHP interfaces are traits over shared objects (`Arc<dyn Trait>` with
`&self` methods); abstract classes are traits that hold a state struct,
whose provided methods are the PHP methods (overridable; `parent::` calls
go to the free functions of the same module). What PHP throws is a
`php_value::Thrown` with PHP's class, message and code. The classes PHP's
reflection would find are declared with `php_reflection::register_class`.
The registry also carries what doctrine/instantiator reads: abstract,
final and internal flags, `trait_exists()`, `enum_exists()` and
`ReflectionClass::newInstanceWithoutConstructor()` (PHP's `Error` and
`ReflectionException` texts, checked against PHP 8.4.27; a blank instance
comes from the class's `new_instance()` factory, or is a `GenericObject`
with the public defaults).

| Contract | Source | Evidence |
|---|---|---|
| `ObjectManager`, `ObjectRepository`, `ConnectionRegistry`, `ManagerRegistry`, `NotifyPropertyChanged`, `PropertyChangedListener`, `Proxy` (with `MARKER`) as traits | `ObjectManager.php`, `ObjectRepository.php`, `ConnectionRegistry.php`, `ManagerRegistry.php`, `NotifyPropertyChanged.php`, `PropertyChangedListener.php`, `Proxy.php` | Compiled use; the tests below |
| `ObjectManagerDecorator` delegates every method to the wrapped manager | `ObjectManagerDecorator.php` | ObjectManagerDecoratorTest (13) |
| `ObjectManager::into_any()`: `$manager instanceof SubInterface` for a sub-interface such as the ORM's `EntityManagerInterface` (the default gives `None`) | `ObjectManager.php` | object_manager_into_any_test (1) |
| `AbstractManagerRegistry`: connections and managers by name, the default ones, `getManagerForClass()` through the proxy interface's parent class, `getRepository()`, `resetManager()`, upstream's `InvalidArgumentException` texts; a service that is not an `ObjectManager` is PHP's `AssertionError` (code 1) | `AbstractManagerRegistry.php` | ManagerRegistryTest (10); recorded `AssertionError` (`tests/persistence_vectors.rs`) |
| Event arguments; `PreUpdateEventArgs`'s change set and its `InvalidArgumentException` | `Event/*.php` | PreUpdateEventArgsTest (4) |
| `AbstractClassMetadataFactory`: loading parents first, `loadMetadata` / `onNotFoundMetadata` / `wakeupReflection`, the PSR-6 cache with the cache salt and key, `getAllMetadata()`, `isTransient()`, proxy class names through the resolver, `MappingException` texts | `Mapping/AbstractClassMetadataFactory.php`, `Mapping/ClassMetadataFactory.php`, `Mapping/ClassMetadata.php`, `Mapping/MappingException.php`, `Mapping/ProxyClassNameResolver.php` | AbstractClassMetadataFactoryTest (6), ClassMetadataFactoryTest (10) |
| `RuntimeReflectionService` and `ReflectionService`: short names, namespaces, parents, accessible properties (`TypedNoDefaultReflectionProperty` for an uninitialized typed property), `hasPublicMethod()` | `Mapping/RuntimeReflectionService.php`, `Mapping/ReflectionService.php` | RuntimeReflectionServiceTest (13) |
| Reflection properties: `RuntimeReflectionProperty` (proxies kept uninitialized while writing), `TypedNoDefaultReflectionProperty`, `EnumReflectionProperty` (`from()` on single values, `array_map` over arrays, PHP's `TypeError` / `ValueError` texts) | `Reflection/*.php` | RuntimeReflectionPropertyTest (3), TypedNoDefaultReflectionPropertyTest (3), EnumReflectionPropertyTest (15); 70 recorded `setValue()` and 6 `getValue()` cases and PHP's reflection exception texts (`tests/data/persistence.json`, oracle/recorders/persistence.php) |
| `MappingDriverChain` with its default driver and namespaces | `Mapping/Driver/MappingDriverChain.php`, `Mapping/Driver/MappingDriver.php` | DriverChainTest (6) |
| `DefaultFileLocator` and `SymfonyFileLocator` (prefixes, separators, `getAllClassNames()`, `fileExists()`, `findMappingFile()` texts) | `Mapping/Driver/DefaultFileLocator.php`, `Mapping/Driver/SymfonyFileLocator.php`, `Mapping/Driver/FileLocator.php` | DefaultFileLocatorTest (8), SymfonyFileLocatorTest (13) |
| `FileDriver` with its class cache, global basename and locator; the implementation's `loadMappingFile()` | `Mapping/Driver/FileDriver.php` | FileDriverTest (11) |
| `ClassNames`, `FileClassLocator` (classes declared in the matched files, also inside a Phar archive), `ColocatedMappingDriver` (paths, exclusions, file extension, transient classes) | `Mapping/Driver/ClassLocator.php`, `Mapping/Driver/ClassNames.php`, `Mapping/Driver/FileClassLocator.php`, `Mapping/Driver/ColocatedMappingDriver.php` | ClassNamesTest (1), FileClassLocatorTest (8), ColocatedMappingDriverTest (6) |
| `phar://` paths in the file functions the locators use: `is_file()`, `is_dir()`, a recursive directory listing (entries sorted by name, `/`-separated), `realpath()` gives `false`; the archive's manifest is read, its signature is not checked | none (PHP's Phar stream wrapper) | FileClassLocatorTest::testWithPharFiles; compared by hand with an archive PHP 8.4.27's `Phar` class wrote |
| `StaticPHPDriver`: `loadMetadata()` calls the class's static `loadMetadata`, class names from paths or a class locator; its public methods in the class table are PHP's four | `Mapping/Driver/StaticPHPDriver.php` | StaticPHPDriverTest (4) |
| `PHPDriver`: a `FileDriver` with the `.php` extension; a mapping file that returns a closure is called with the metadata; otherwise `Error` (not `CompileError`) from the first include falls back to the legacy include with `$metadata` in scope and triggers the `pull/450` deprecation; errors from the closure propagate. What including a file does is declared with `register_mapping_file()` | `Mapping/Driver/PHPDriver.php` | PHPDriverTest (4, with both `TestWith` rows); port tests for `CompileError`, `Exception` and the double include |

Not reproduced, and so not claimed:

- Reflection knows only registered classes (`php_reflection`), not the
  classes PHP would autoload; `FileClassLocator` finds a class by the file
  it is registered with, not by including the file. An object's
  properties are found by name (`ReflectionObject`); a private property a
  child class declares again is a value of its own only on an object that
  says so (`ReflectionObject::raw_property_key()`). Writing to an
  object of an unregistered type is an `Error` whose text is the port's.
- PHP's `TypeError`s for user functions end with `, called in <file> on
  line <line>`; the port's stop before that tail.
- `EnumReflectionProperty` passes `null` in an array to `from()` as `0`, as
  PHP 8.4 does, without PHP's deprecation notice. Assigning an enum of
  another class is checked by the typed property in PHP, not by the port.
- A Phar archive's signature is not checked, so a tampered or unsigned
  archive is read where PHP (`phar.require_hash`) refuses it; reading an
  entry's contents is not supported (including a file is declared, see
  above).
- `setMetadataFor()` through the erased `ClassMetadataFactory` with metadata
  of another type is a `TypeError` whose text is the port's.
- The PSR-6 cache (`cache::ArrayCachePool`) keeps shared values, not
  serialized copies.
- Paths are strings; `realpath()` follows the platform.
- `PHPDriver` runs no PHP: a mapping file is found by its `realpath()` in
  the `register_mapping_file()` table. Including a file that is not
  registered throws a `LogicException` whose text is the port's.
  `loadMappingFile()` outside `loadMetadataForClass()` (a global basename,
  `getElement()`) always throws PHP's uninitialized typed property
  `Error`; PHP would reuse the metadata of the last call.
- Deprecations (`deprecations`) are counted per thread, while tracking is
  enabled, and their messages are not kept.
