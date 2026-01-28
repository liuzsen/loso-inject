# loso-inject

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**[📖 中文文档](docs/README.zh-CN.md)** | **English**

---

loso-inject is a compile-time dependency injection framework based on Rust's type system. It leverages the powerful type system to resolve dependencies at compile time, achieving zero runtime overhead for dependency injection.

Unlike other DI frameworks, loso-inject does not use runtime reflection. Instead, it utilizes Rust's type system and procedural macros to generate dependency trees at compile time, ensuring both type safety and optimal performance.

## Quick Start

### 1. Add Dependency

```shell
cargo add loso-inject
```

### 2. Define Types and Mark for Injection

```rust
use loso_inject::Inject;

// Configuration class - concrete type, injected as Instance
struct Config {
    is_production: bool,
}

// Logger service - Transient type, creates new instance for each dependency
#[derive(Inject)]
pub struct ConsoleLogger;

// User service - depends on Config and Logger
#[derive(Inject)]
pub struct UserService<L> {
    config: Config,  // Extracted from TypeFactory's pre-injected instance
    logger: L,       // Auto-generated via L::inject()
}
```

### 3. Create Dependency Tree

```rust
use loso_inject::TypeFactory;

fn main() {
    // Create TypeFactory and inject Config instance
    let factory = TypeFactory::new()
        .add_instance(Config { is_production: false });

    // Generate complete dependency tree
    let _service: UserService<ConsoleLogger> = factory.produce();

    println!("Dependency injection successful!");
}
```

📚 **More Examples**: See [Usage](#usage) and [examples/](#example-projects) directory

## Features

- **Compile-time Dependency Resolution**: All dependency relationships are determined through the type system at compile time, achieving true zero runtime overhead
- **Type Safety**: Leverages Rust's type system to guarantee correctness of dependency injection
- **Flexible Injection Methods**: Supports both derive macros and attribute macros
- **Multiple Lifecycles**: Supports Transient, Singleton, and Instance lifecycles
- **Compile-time Error Checking**: Dependency conflicts or missing dependencies result in compile-time errors, not runtime crashes
- **Procedural Macro Support**: Provides both derive and attribute macros for different use cases

## Core Concepts

### Dependency Injection Mechanism

The framework automatically selects injection strategies based on field types:

| Field Type | Injection Strategy | Use Cases | Example |
|-----------|-------------------|-----------|---------|
| **Concrete Type** | Instance | Configuration, shared data | `Config`, `Database` |
| **Generic Type** | Transient | Create new instance each time | `Logger`, `Service` |
| **Generic + Singleton** | Singleton | Unique within context | `ConnectionPool` |

#### 1. Concrete Types (Instance)

If a field is a concrete type (like `String`, `Config`), it extracts a pre-injected instance from the `context`.

**Characteristics**:
- Each concrete type can only be depended on once throughout the dependency tree
- If the instance doesn't exist or is depended on more than once, a compile error occurs
- If the same type needs to be injected multiple times, add field attribute `#[inject(instance_clone)]`

#### 2. Generic Types (Transient/Singleton)

If a field includes generic parameters, it calls `T::inject()` function to automatically generate the instance.

**Characteristics**:
- Transient: Creates a new instance each time it's depended on
- Singleton: Only instantiated once within the same injection context

### Lifecycle Management

#### 1. Transient

Types marked with `#[derive(Inject)]` create a new instance each time they're depended on.

```rust
#[derive(Inject)]
pub struct ConsoleLogger;
```

**Use Cases**: Stateless services, scenarios requiring a fresh instance each time

#### 2. Singleton

Types marked with `#[derive(InjectSingleton)]` are only instantiated once within the same injection context.

```rust
#[derive(Clone, InjectSingleton)]
pub struct CounterImpl {
    count: Arc<AtomicU32>,
}
```

**Use Cases**: Stateful services, objects requiring shared state

**Note**:
- Singleton is not globally unique, but unique within an injection context (dependency tree)
- Must implement `Clone` trait for sharing instances within the dependency tree

#### 3. Instance

Concrete type instances pre-injected via `TypeFactory::add_instance()`.

```rust
let config = Config { is_production: false };
let factory = TypeFactory::new().add_instance(config);
```

**Use Cases**: Configuration objects, external dependencies, pre-created shared resources

### Dependency Injection Context

`TypeFactory` is the core of the framework, responsible for:

1. **Managing Instances**: Stores Singleton instances and pre-injected Instance instances
2. **Resolving Dependencies**: Automatically builds complete dependency trees based on types
3. **Creating Objects**: Creates target objects and all their dependencies through the `produce()` method

Think of TypeFactory as an "object assembly factory."

## Usage

### Method 1: Derive Macro

The simplest approach, suitable for standard structs:

```rust
use loso_inject::Inject;

// 1. Define concrete type (Instance) - no need to derive Inject
struct Config {
    is_production: bool,
}

// 2. Define generic type (Transient) - use #[derive(Inject)]
#[derive(Inject)]
pub struct ConsoleLogger;

// 3. Define dependent type - mix Instance and Transient
#[derive(Inject)]
struct UserService<L> {
    config: Config,  // Instance: extracted from TypeFactory's pre-injected instance
    logger: L,       // Transient: calls L::inject() to auto-generate new instance
}

// 4. Other Transient types
#[derive(Inject)]
struct Logger;

fn main() {
    // 5. Create TypeFactory and inject Config instance
    let factory = TypeFactory::new()
        .add_instance(Config { is_production: false });

    // 6. Generate complete dependency tree
    let _svc: UserService<Logger> = factory.produce();
}
```

### Method 2: Attribute Macro

Use when you need custom constructors:

```rust
use loso_inject_macros::inject;

struct AA<B, D> {
    _b: B,
    phantom: std::marker::PhantomData<D>,
}

#[inject]
impl<B, D> AA<B, D> {
    // Framework automatically calls new() function and injects dependency parameters
    fn new(b: B) -> Self {
        println!("Creating AA instance");
        Self {
            _b: b,
            phantom: std::marker::PhantomData,
        }
    }
}
```

**Use Cases**:
- Need custom construction logic
- Need to execute additional initialization code during construction
- Struct contains PhantomData or other special fields

## Field Attributes Reference

The framework provides the following field attributes to control injection behavior:

### `#[inject(default)]`

Generate field value using `Default::default()`.

```rust
#[derive(Inject)]
struct MyStruct {
    #[inject(default)]
    count: u8,  // equivalent to count: u8::default()
}

// Attribute macro usage
#[inject]
impl MyStruct {
    fn new(#[default] count: u8) -> Self {
        Self { count }
    }
}
```

### `#[inject(instance)]`

Extract a pre-injected instance from the injection context.

**Constraints**:
- Can only appear once throughout the dependency tree
- Must be pre-injected via `TypeFactory::add_instance()`
- If instance doesn't exist or is depended on more than once, a compile error occurs

**Note**: For concrete type fields, this attribute is **optional** (framework automatically infers it)

```rust
#[derive(Inject)]
struct UserService {
    config: Config,  // No need for #[inject(instance)], framework auto-infers
}
```

### `#[inject(instance_clone)]`

Get a clone of the instance from the injection context, allowing the same type to be depended on multiple times.

**Characteristics**:
- Instance is not removed, can be depended on multiple times
- Field type must implement `Clone`
- Must be pre-injected via `TypeFactory::add_instance()`

**Use Cases**: Multiple services need to share the same configuration object or resource

```rust
#[derive(Inject)]
struct MyService {
    #[inject(instance_clone)]
    config: Config,  // Allows multiple services to share the same Config
}
```

## API Quick Reference

### Derive Macros

- `#[derive(Inject)]` - Implement `Inject` trait for a type (Transient lifecycle)
- `#[derive(InjectSingleton)]` - Implement `InjectSingleton` trait for a type (Singleton lifecycle)

### Attribute Macros

- `#[inject]` - Implement dependency injection for an impl block's `new` function
- `#[inject_singleton]` - Implement singleton dependency injection for an impl block's `new` function

## Example Projects

See the `examples/` directory for complete runnable examples:

| File | Description | Features Covered |
|-----|-------------|------------------|
| [`inject_derive.rs`](examples/inject_derive.rs) | Complete application example using derive macros | Mixed use of Transient, Singleton, and Instance |
| [`inject_attribute.rs`](examples/inject_attribute.rs) | Custom constructors using attribute macros | Custom new function, default attribute, instance_clone |

### Running Examples

```shell
# Run derive macro example
cargo run --example inject_derive

# Run attribute macro example
cargo run --example inject_attribute
```

## FAQ

### Q: What's the difference between Instance and Singleton types?

**A**:
- **Instance**: Pre-created external instances via `TypeFactory::add_instance()`
- **Singleton**: Internally managed instances that are created only once within the same injection context

### Q: When should I use `#[inject(instance_clone)]`?

**A**: When you need multiple services to share the same pre-injected instance. For example, multiple services need access to the same configuration object.

### Q: Why does Singleton require `Clone`?

**A**: Because Singleton may be referenced by multiple nodes in the dependency tree, and `Clone` is used to implement sharing. It's recommended to use `Arc` to wrap shared state.

### Q: How to solve compile-time error "instance not found"?

**A**: Ensure you've injected all required concrete type instances via `TypeFactory::add_instance()`.

## Performance Characteristics

loso-inject's design philosophy is **zero runtime overhead**:

- ✅ **Compile-time Resolution**: All dependency relationships determined at compile time
- ✅ **No Reflection**: No runtime reflection mechanisms used
- ✅ **No Dynamic Dispatch**: All types are statically dispatched
- ✅ **Inline Optimization**: Generated code can be optimized and inlined by the compiler
- ✅ **Zero Allocation**: The dependency injection process itself involves no heap allocation

### Performance Comparison

Compared to traditional DI frameworks using runtime reflection, loso-inject:
- Dependency injection overhead: **0ns** (completed at compile time)
- Binary size increase: **Minimal** (only generates necessary construction code)
- Startup time: **No impact**
