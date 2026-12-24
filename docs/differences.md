# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-persistence` and
`doctrine/persistence` 4.2.1. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | Reflection finds every class that PHP can autoload. | It finds the classes that the program declared with `php_reflection::register_class()`. | A Rust program has no class table at run time. | `mapping_vectors.rs::names_of_classes` |
| 2 | `FileClassLocator` includes each file, then takes the classes that the file declared. | It takes the registered classes whose `ClassInfo::file` is one of the files. The classes come in the order of their registration. | A Rust program runs no PHP files. | `file_class_locator_test.rs`; `mapping_vectors.rs::file_class_locator_directories` |
| 3 | `PHPDriver` includes a mapping file. | It calls the function that `register_mapping_file()` declared for the file. A file that is not registered gives a `LogicException` with a text of the port. | A Rust program runs no PHP files. | `php_driver_test.rs` |
| 4 | `PHPDriver::getElement()`, or a global file name, uses the metadata of the last `loadMetadataForClass()` call. | It always gives the `Error` that PHP gives before the first call. | The driver does not keep the metadata after a call. PHP gives this error too when no class was loaded before. | No test |
| 5 | `StaticPHPDriver` calls the static method `loadMetadata()` of the class. | It calls the function that `ClassInfo::load_metadata` holds. | Rust cannot call a method by the name of its class. | `static_php_driver_test.rs::testLoadMetadata`; `mapping_vectors.rs::names_of_classes` |
| 6 | Reflection reads and writes the properties of every object. | It does this for the types in `register_reflection_object()`. A write to another type is an `Error` with a text of the port. | Rust has no reflection of fields. | `runtime_reflection_property_test.rs` |
| 7 | A write to a typed property checks the type. | The object that receives the value checks it, in its `set_raw_property()`. | The port does not know the fields of the object. | `mapping_vectors.rs::a_failed_write_leaves_the_proxy_initialized` |
| 8 | The `TypeError` for an argument ends with `, called in <file> on line <line>`. | The message stops before this end. | There is no PHP file and line. | `persistence_vectors.rs::enum_reflection_property_set_value` |
| 9 | `EnumReflectionProperty` reports a deprecation for `null` in an array of integer values. | It takes `null` as `0`, as PHP does, without the deprecation. | PHP itself gives this notice, not the package. The result is the same. | `persistence_vectors.rs` |
| 10 | `EnumReflectionProperty::getValue()` without an object gives `null`. | The object is a required argument. | Rust has no optional arguments. | Types |
| 11 | An abstract class has protected methods and properties. `parent::method()` calls the method of the abstract class. | It is a trait with a state struct. The functions of the module replace `parent::method()`. | Rust has no class inheritance. | `abstract_class_metadata_factory_test.rs`; `manager_registry_test.rs` |
| 12 | `$manager instanceof EntityManagerInterface` works for every object manager. | The manager gives its more specific interface in `ObjectManager::into_any()`. | A Rust trait object does not know its other traits. | `object_manager_into_any_test.rs` |
| 13 | `setMetadataFor()` with the metadata of another class is a `TypeError` of PHP. | It is a `TypeError` with a text of the port. | A factory in Rust holds one type of metadata. | No test |
| 14 | A PSR-6 pool stores a serialized copy of the metadata. | `ArrayCachePool` stores the shared value. | Rust has no `serialize()` for every type. | `class_metadata_factory_test.rs::testGetCachedMetadata` |
| 15 | `getPaths()` keeps the array keys, so removed duplicates leave gaps. `getParentClasses()` has the class names as keys. | Both are lists. | The callers use only the values. | `mapping_vectors.rs::default_file_locator`; `runtime_reflection_service_test.rs::testGetParentClasses` |
| 16 | A namespace or a class name that is only digits becomes an integer key, and then `str_starts_with()` gives a `TypeError`. | It stays a string. | PHP does not permit such a class name. | No test |
| 17 | `SymfonyFileLocator` uses the first byte of a longer namespace separator in some places. | It uses the first character. | The results are the same for ASCII separators. A part of a UTF-8 character is not a useful file name. | `mapping_vectors.rs::symfony_file_locator` |
| 18 | PHP checks the signature of a Phar archive, and can read the files in it. | The signature is not checked. The port lists the files, and does not read them. | The locators only need the names of the files. | `file_class_locator_test.rs::testWithPharFiles` |
| 19 | An exception from the error handler for a deprecation leaves the function. The message names the caller. | The exception is dropped, and the message has `native code:0`. | The functions that trigger the deprecations have no error result for it. | `php_driver_test.rs::testLoadMetadata` |
