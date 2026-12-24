<?php
// Records what the mapping classes of doctrine/persistence answer, for
// tests/mapping_vectors.rs: class names with a leading backslash or another
// case, StaticPHPDriver::loadMetadataForClass(), a failed write to a proxy,
// and drawn calls of the file locators, FileDriver and MappingDriverChain.
// The drawn numbers come from a seeded generator, so a new recording gives
// the same file. Loads the package from upstream/doctrine/persistence.

namespace {
    ini_set('display_errors', 'stderr');
    require __DIR__ . '/lib/typed.php';

    spl_autoload_register(static function (string $class): void {
        $prefix = 'Doctrine\\Persistence\\';
        if (str_starts_with($class, $prefix)) {
            require __DIR__ . '/../../upstream/doctrine/persistence/src/'
                . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
        }
    });
}

namespace App {
    use Doctrine\Persistence\Mapping\ClassMetadata;
    use Doctrine\Persistence\Mapping\Driver\FileDriver;
    use Doctrine\Persistence\Mapping\Driver\MappingDriver;
    use Doctrine\Persistence\Proxy;

    interface Contract
    {
    }

    trait Shared
    {
    }

    enum Level
    {
        case Low;
    }

    class Base
    {
        public string $title = 'base';
        private string $hidden = 'base hidden';
        protected int $count;

        public static function loadMetadata(ClassMetadata $metadata): void
        {
        }

        protected function guarded(): void
        {
        }
    }

    final class Child extends Base implements Contract
    {
        public int $size;
        private string $secret = 'child secret';
    }

    class Plain
    {
        public function loadMetadata(ClassMetadata $metadata): void
        {
        }
    }

    final class LazyProxy implements Proxy
    {
        public int $number = 1;
        private bool $initialized = false;

        public function __load(): void
        {
        }

        public function __isInitialized(): bool
        {
            return $this->initialized;
        }

        public function __setInitialized(bool $initialized): void
        {
            $this->initialized = $initialized;
        }
    }

    /** Mapping files are lists of class names; "!" in one throws. */
    final class ListFileDriver extends FileDriver
    {
        /** @var list<string> */
        public array $loaded = [];

        protected function loadMappingFile(string $file): array
        {
            $this->loaded[] = $file;
            $content        = trim(file_get_contents($file));
            if ($content === '!') {
                throw new \RuntimeException('broken file');
            }

            $elements = [];
            foreach (array_filter(explode("\n", $content)) as $line) {
                $elements[$line] = $file;
            }

            return $elements;
        }

        public function loadMetadataForClass(string $className, ClassMetadata $metadata): void
        {
        }
    }

    final class NamedDriver implements MappingDriver
    {
        /** @param list<string> $classes */
        public function __construct(public readonly string $name, private readonly array $classes, public \ArrayObject $log)
        {
        }

        public function loadMetadataForClass(string $className, ClassMetadata $metadata): void
        {
            $this->log[] = $this->name . ' loads ' . $className;
        }

        public function getAllClassNames(): array
        {
            $this->log[] = $this->name . ' lists';

            return $this->classes;
        }

        public function isTransient(string $className): bool
        {
            $this->log[] = $this->name . ' transient ' . $className;

            return ! in_array($className, $this->classes, true);
        }
    }
}

namespace {
    use App\Child;
    use App\LazyProxy;
    use App\ListFileDriver;
    use App\NamedDriver;
    use Doctrine\Persistence\Mapping\ClassMetadata;
    use Doctrine\Persistence\Mapping\Driver\DefaultFileLocator;
    use Doctrine\Persistence\Mapping\Driver\FileClassLocator;
    use Doctrine\Persistence\Mapping\Driver\MappingDriverChain;
    use Doctrine\Persistence\Mapping\Driver\StaticPHPDriver;
    use Doctrine\Persistence\Mapping\Driver\SymfonyFileLocator;
    use Doctrine\Persistence\Mapping\RuntimeReflectionService;
    use Doctrine\Persistence\Reflection\RuntimeReflectionProperty;

    mt_srand(4021);

    function draw(array $from): mixed
    {
        return $from[mt_rand(0, count($from) - 1)];
    }

    function draw_list(array $from, int $most): array
    {
        $list = [];
        for ($i = mt_rand(0, 9) === 0 ? 0 : mt_rand(1, $most); $i > 0; $i--) {
            $list[] = draw($from);
        }

        return $list;
    }

    $root = sys_get_temp_dir() . '/mapping';

    /** The result, or what was thrown, with the root directory masked. */
    function result(callable $call): mixed
    {
        global $root;
        $mask = static fn (string $s): string => str_replace([$GLOBALS['root'] . '/', $GLOBALS['root']], ['ROOT/', 'ROOT'], $s);
        try {
            $value = [$call()];
            array_walk_recursive($value, static function (&$v) use ($mask): void {
                $v = is_string($v) ? $mask($v) : $v;
            });

            return ['value' => $value[0]];
        } catch (Throwable $e) {
            return ['throws' => [$e::class, $mask($e->getMessage()), $e->getCode()]];
        }
    }

    $metadata = new class implements ClassMetadata {
        public function getName(): string { return 'X'; }
        public function getIdentifier(): array { return []; }
        public function getReflectionClass(): ReflectionClass { return new ReflectionClass(self::class); }
        public function isIdentifier(string $fieldName): bool { return false; }
        public function hasField(string $fieldName): bool { return false; }
        public function hasAssociation(string $fieldName): bool { return false; }
        public function isSingleValuedAssociation(string $fieldName): bool { return false; }
        public function isCollectionValuedAssociation(string $fieldName): bool { return false; }
        public function getFieldNames(): array { return []; }
        public function getIdentifierFieldNames(): array { return []; }
        public function getAssociationNames(): array { return []; }
        public function getTypeOfField(string $fieldName): string|null { return null; }
        public function getAssociationTargetClass(string $assocName): string|null { return null; }
        public function isAssociationInverseSide(string $assocName): bool { return false; }
        public function getAssociationMappedByTargetField(string $assocName): string { return ''; }
        public function getIdentifierValues(object $object): array { return []; }
    };

    // Names of classes.
    $names   = [];
    $service = new RuntimeReflectionService();
    $static  = new StaticPHPDriver([]);
    foreach (['App\Child', 'App\Base', 'App\Plain', 'App\Contract', 'App\Shared', 'App\Level', 'App\Missing', 'Missing', ''] as $class) {
        foreach (array_unique([$class, '\\' . $class, '\\\\' . $class, strtolower($class), '\\' . strtoupper($class), $class . '\\']) as $name) {
            $names[] = [
                'name' => $name,
                'exists' => [class_exists($name), interface_exists($name), trait_exists($name), enum_exists($name)],
                'is_a' => array_map(static fn (string $parent): bool => is_a($name, $parent, true), ['App\Base', '\App\Base', '\\\\App\Base', 'app\contract', '\APP\CONTRACT']),
                'method_exists' => [method_exists($name, 'loadMetadata'), method_exists($name, 'GUARDED'), method_exists($name, 'nope')],
                'parents' => result(static fn () => array_values($service->getParentClasses($name))),
                'short' => result(static fn () => $service->getClassShortName($name)),
                'namespace' => result(static fn () => $service->getClassNamespace($name)),
                'class' => result(static fn () => $service->getClass($name)->getName()),
                'public' => array_map(static fn (string $method): bool => $service->hasPublicMethod($name, $method), ['loadMetadata', 'LOADMETADATA', 'guarded', 'nope']),
                'transient' => $static->isTransient($name),
                'load' => result(static fn () => $static->loadMetadataForClass($name, $metadata)),
                'properties' => array_map(static fn (string $property) => result(static function () use ($service, $name, $property) {
                    $accessor = $service->getAccessibleProperty($name, $property);

                    return [$accessor::class, $accessor->class, $accessor->getValue(new Child())];
                }), $name === '' ? [] : ['title', 'count', 'size', 'secret', 'nope']),
            ];
        }
    }

    // A write that fails leaves the proxy marked as initialized.
    $proxy    = new LazyProxy();
    $property = new RuntimeReflectionProperty(LazyProxy::class, 'number');
    $write    = [
        'good' => result(static fn () => $property->setValue($proxy, 2)),
        'after_good' => $proxy->__isInitialized(),
        'bad' => result(static fn () => $property->setValue($proxy, 'text')),
        'after_bad' => $proxy->__isInitialized(),
    ];

    // The files that the drawn calls look at.
    $files = [
        'a/User.yml' => "App\\User\nUser\n",
        'a/App.User.yml' => "App\\User\n",
        'a/App.Blog.Post.yml' => "App\\Blog\\Post\nApp\\User\n",
        'a/App_Blog_Post.yml' => "App\\Blog\\Post\n",
        'a/global.yml' => "App\\User\nApp\\World\n",
        'a/readme.txt' => "x\n",
        'a/noextension' => "x\n",
        'a/.yml' => "x\n",
        'a/sub/Post.yml' => "App\\Blog\\Post\nPost\n",
        'a/sub/deep/Tag.orm.yml' => "App\\Tag\n",
        'a/sub.dir/Item.yml' => "Item\n",
        'b/User.yml' => "User\n",
        'b/User.orm.yml' => "App\\Blog\\User\n",
        'b/global.yml' => "App\\World\nApp\\Other\n",
        'b/Broken.yml' => "!\n",
        'b/Post.php.yml' => "Post\n",
        'c/global.yml' => "!\n",
        'd/keep.txt' => "x\n",
    ];
    foreach ($files as $file => $content) {
        @mkdir(dirname("$root/$file"), 0777, true);
        file_put_contents("$root/$file", $content);
    }

    $classes    = ['User', 'Post', 'Item', 'App\User', 'App\Blog\Post', 'App\Blog\User', 'App\Tag', 'App\deep\Tag', 'App\sub\Post', 'App\sub\deep\Tag', 'App\World', 'App\Broken', 'Broken', 'App\Missing', 'App\Missing\\', '\App\User', 'App\\', 'App', ''];
    $paths      = ["$root/a", "$root/b", "$root/a/sub", "$root/d"];
    $morePaths  = [...$paths, "$root/a/", "$root/c", "$root/missing"];
    $extensions = ['.yml', '.yml', '.yml', '.orm.yml', '.txt', '', null];
    $sorted     = static function (array $list): array {
        sort($list, SORT_STRING);

        return $list;
    };

    $defaults = [];
    for ($run = 0; $run < 120; $run++) {
        $given     = draw_list($morePaths, 3);
        $added     = draw_list($morePaths, 2);
        $extension = draw($extensions);
        $locator   = new DefaultFileLocator($given, $extension);
        $locator->addPaths($added);
        $calls = [];
        for ($i = 0; $i < 6; $i++) {
            $class   = draw($classes);
            $calls[] = [$class, $locator->fileExists($class), result(static fn () => $locator->findMappingFile($class))];
        }

        $global     = draw(['', 'global', 'User']);
        $defaults[] = [
            'paths' => result(static fn () => $given)['value'],
            'added' => result(static fn () => $added)['value'],
            'extension' => $extension,
            'get_paths' => result(static fn () => array_values($locator->getPaths()))['value'],
            'calls' => $calls,
            'global' => $global,
            'all' => result(static fn () => $sorted($locator->getAllClassNames($global))),
        ];
    }

    $symfony = [];
    for ($run = 0; $run < 200; $run++) {
        $given = $added = [];
        foreach (draw_list($morePaths, 3) as $path) {
            $given[$path] = draw(['App', 'App\Blog', 'User', '', 'App\\']);
        }

        foreach (draw_list($morePaths, 2) as $path) {
            $added[$path] = draw(['App', 'App\sub']);
        }

        $extension = draw($extensions);
        $separator = draw(['.', '.', '_', '..', '-.']);
        $locator   = new SymfonyFileLocator($given, $extension, $separator);
        $locator->addNamespacePrefixes($added);
        $calls = [];
        for ($i = 0; $i < 6; $i++) {
            $class   = draw($classes);
            $calls[] = [$class, $locator->fileExists($class), result(static fn () => $locator->findMappingFile($class))];
        }

        $pairs     = static fn (array $map): array => array_map(static fn ($path) => [str_replace($root, 'ROOT', $path), $map[$path]], array_keys($map));
        $global    = draw(['', 'global', 'User', null]);
        $symfony[] = [
            'prefixes' => $pairs($given),
            'added' => $pairs($added),
            'extension' => $extension,
            'separator' => $separator,
            'get_paths' => result(static fn () => $locator->getPaths())['value'],
            'get_prefixes' => $pairs($locator->getNamespacePrefixes()),
            'calls' => $calls,
            'global' => $global,
            'all' => result(static fn () => $sorted($locator->getAllClassNames($global))),
        ];
    }

    // Which files a FileClassLocator takes, without including them.
    $directories = [];
    for ($run = 0; $run < 80; $run++) {
        $given         = draw_list($morePaths, 2);
        $excluded      = draw_list(["$root/a/sub", "$root/a/s", "$root/a/sub.dir", "$root/b/User.yml", "$root/missing", "$root/a/../b"], 2);
        $extension     = draw(['.yml', 'yml', '.orm.yml', 'r.yml', '.y?l', '', 'User.yml']);
        $directories[] = [
            'directories' => result(static fn () => $given)['value'],
            'excluded' => str_replace($root, 'ROOT', $excluded),
            'extension' => $extension,
            'files' => result(static function () use ($given, $excluded, $extension, $sorted) {
                $locator = FileClassLocator::createFromDirectories($given, $excluded, $extension);
                $found   = [];
                foreach ((new ReflectionProperty($locator, 'files'))->getValue($locator) as $file) {
                    $found[] = $file->getRealPath();
                }

                return $sorted($found);
            }),
        ];
    }

    $drivers = [];
    for ($run = 0; $run < 200; $run++) {
        $given     = draw_list([...$paths, ...$paths, "$root/c"], 3);
        $extension = draw(['.yml', '.yml', '.yml', '.orm.yml']);
        $global    = draw(['', 'global', 'global', 'User']);
        $driver    = new ListFileDriver($given, $extension);
        $driver->setGlobalBasename($global);
        $calls = [];
        for ($i = 0; $i < 6; $i++) {
            $class   = draw($classes);
            $method  = draw(['getElement', 'isTransient', 'getAllClassNames']);
            // The located names come in the order of the directory.
            $calls[] = $method === 'getAllClassNames'
                ? [$method, null, result(static fn () => $sorted($driver->getAllClassNames()))]
                : [$method, $class, result(static fn () => $driver->$method($class))];
        }

        $drivers[] = [
            'paths' => result(static fn () => $given)['value'],
            'extension' => $extension,
            'global' => $global,
            'calls' => $calls,
            'loaded' => result(static fn () => $driver->loaded)['value'],
        ];
    }

    $chains     = [];
    $chainNames = ['App\User', 'App\Blog\Post', 'App\Blog\Tag', 'App\BlogOther', 'Other\Item', 'stdClass', 'app\user'];
    for ($run = 0; $run < 200; $run++) {
        $log     = new ArrayObject();
        $lists   = [draw_list($chainNames, 4), draw_list($chainNames, 4), draw_list($chainNames, 4)];
        $pool    = array_map(static fn (int $i) => new NamedDriver("d$i", $lists[$i], $log), [0, 1, 2]);
        $chain   = new MappingDriverChain();
        $added   = [];
        for ($i = mt_rand(0, 4); $i > 0; $i--) {
            $added[] = [$n = mt_rand(0, 2), $namespace = draw(['App', 'App\\', 'App\Blog', 'App\Blog\\', 'Other', '', 'App\User'])];
            $chain->addDriver($pool[$n], $namespace);
        }

        $default = draw([null, 0, 1, 2]);
        if ($default !== null) {
            $chain->setDefaultDriver($pool[$default]);
        }

        $calls = [];
        for ($i = 0; $i < 5; $i++) {
            $class   = draw($chainNames);
            $method  = draw(['isTransient', 'getAllClassNames', 'loadMetadataForClass']);
            $calls[] = [$method, $class, result(static fn () => match ($method) {
                'getAllClassNames' => $chain->getAllClassNames(),
                'isTransient' => $chain->isTransient($class),
                default => $chain->loadMetadataForClass($class, $metadata),
            })];
        }

        $chains[] = [
            'lists' => $lists,
            'added' => $added,
            'default' => $default,
            'drivers' => array_map(null, array_keys($chain->getDrivers()), array_column($chain->getDrivers(), 'name')),
            'calls' => $calls,
            'log' => $log->getArrayCopy(),
        ];
    }

    echo json_encode([
        'php' => PHP_VERSION,
        'names' => $names,
        'write' => $write,
        'files' => $files,
        'default_file_locator' => $defaults,
        'symfony_file_locator' => $symfony,
        'directories' => $directories,
        'file_driver' => $drivers,
        'chain' => $chains,
    ], JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
}
