# loso-inject

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

loso-inject 是一个基于 Rust 类型系统的编译时依赖注入框架，通过强大的类型系统在编译期解析依赖关系，实现零运行时开销的依赖注入。

与其他 DI 框架不同，loso-inject 不使用运行时反射，而是利用 Rust 的类型系统和过程宏在编译期生成依赖树，既保证了类型安全，又确保了最佳性能。

## 快速开始

### 1. 添加依赖

```shell
cargo add loso-inject
```

### 2. 定义类型并标记注入

```rust
use loso_inject::Inject;

// 配置类 - 具体类型，作为 Instance 注入
struct Config {
    is_production: bool,
}

// 日志服务 - Transient 类型，每次依赖创建新实例
#[derive(Inject)]
pub struct ConsoleLogger;

// 用户服务 - 依赖 Config 和 Logger
#[derive(Inject)]
pub struct UserService<L> {
    config: Config,  // 从 TypeFactory 提取预先注入的实例
    logger: L,       // 通过 L::inject() 自动生成
}
```

### 3. 创建依赖树

```rust
use loso_inject::TypeFactory;

fn main() {
    // 创建 TypeFactory 并注入 Config 实例
    let factory = TypeFactory::new()
        .add_instance(Config { is_production: false });

    // 生成完整的依赖树
    let _service: UserService<ConsoleLogger> = factory.produce();

    println!("Dependency injection successful!");
}
```

📚 **更多示例**：查看 [完整示例](#使用方式) 和 [examples/](#示例项目) 目录

## 特性

- **编译时依赖解析**：所有依赖关系在编译期通过类型系统确定，实现真正的零运行时开销
- **类型安全**：利用 Rust 的类型系统保证依赖注入的正确性
- **灵活的注入方式**：支持 derive 宏和 attribute 宏两种方式
- **多种生命周期管理**：支持 Transient、Singleton 和 Instance 三种生命周期
- **编译时错误检查**：依赖冲突或缺失会在编译期报错，而不是运行时崩溃
- **过程宏支持**：提供 derive 和 attribute 两种宏方式，满足不同使用场景

## 核心概念

### 依赖注入机制

框架根据字段类型自动选择注入策略：

| 字段类型 | 注入策略 | 使用场景 | 示例 |
|---------|---------|---------|-----|
| **具体类型** | Instance | 配置、共享数据 | `Config`, `Database` |
| **泛型类型** | Transient | 每次创建新实例 | `Logger`, `Service` |
| **泛型 + Singleton** | Singleton | 上下文内唯一 | `ConnectionPool` |

#### 1. 具体类型（Instance）

如果字段是具体类型（如 `String`、`Config`），则从`上下文`中提取预先注入的实例。

**特点**：
- 每个具体类型在整个依赖树中最多只能被依赖一次
- 如果实例不存在或被依赖超过一次，会产生编译错误
- 如果同一个类型需要被注入多次，请添加字段属性 `#[inject(instance_clone)]`

#### 2. 泛型类型（Transient/Singleton）

如果字段包含泛型参数，则调用 `T::inject()` 函数自动生成实例。

**特点**：
- Transient：每次被依赖时都会创建新实例
- Singleton：在同一个注入上下文中只会被实例化一次

### 生命周期管理

#### 1. Transient（瞬态）

使用 `#[derive(Inject)]` 标记的类型，每次被依赖时都会创建新实例。

```rust
#[derive(Inject)]
pub struct ConsoleLogger;
```

**使用场景**：无状态的服务、每次需要新实例的场景

#### 2. Singleton（单例）

使用 `#[derive(InjectSingleton)]` 标记的类型，在同一个注入上下文中只会被实例化一次。

```rust
#[derive(Clone, InjectSingleton)]
pub struct CounterImpl {
    count: Arc<AtomicU32>,
}
```

**使用场景**：有状态的服务、需要共享状态的对象

**注意**：
- Singleton 不是全局唯一的实例，而是在一个注入上下文（依赖树）中唯一
- 必须实现 `Clone` trait，用于在依赖树中共享实例

#### 3. Instance（实例）

通过 `TypeFactory::add_instance()` 预先注入的具体类型实例。

```rust
let config = Config { is_production: false };
let factory = TypeFactory::new().add_instance(config);
```

**使用场景**：配置对象、外部依赖、预先创建的共享资源

### 依赖注入上下文

`TypeFactory` 是框架的核心，负责：

1. **管理实例**：存储 Singleton 实例和预先注入的 Instance 实例
2. **解析依赖**：根据类型自动构建完整的依赖树
3. **生成对象**：通过 `produce()` 方法创建目标对象及其所有依赖

可以将 TypeFactory 理解为"对象的组装工厂"。

## 使用方式

### 方式一：Derive 宏

最简单的使用方式，适用于标准的结构体：

```rust
use loso_inject::Inject;

// 1. 定义具体类型（Instance）- 不需要 derive Inject
struct Config {
    is_production: bool,
}

// 2. 定义泛型类型（Transient）- 使用 #[derive(Inject)]
#[derive(Inject)]
pub struct ConsoleLogger;

// 3. 定义依赖类型 - 混合使用 Instance 和 Transient
#[derive(Inject)]
struct UserService<L> {
    config: Config,  // Instance: 从 TypeFactory 提取预先注入的实例
    logger: L,       // Transient: 调用 L::inject() 自动生成新实例
}

// 4. 其他 Transient 类型
#[derive(Inject)]
struct Logger;

fn main() {
    // 5. 创建 TypeFactory 并注入 Config 实例
    let factory = TypeFactory::new()
        .add_instance(Config { is_production: false });

    // 6. 生成完整的依赖树
    let _svc: UserService<Logger> = factory.produce();
}
```

### 方式二：Attribute 宏

当你需要自定义构造函数时使用：

```rust
use loso_inject_macros::inject;

struct AA<B, D> {
    _b: B,
    phantom: std::marker::PhantomData<D>,
}

#[inject]
impl<B, D> AA<B, D> {
    // 框架会自动调用 new() 函数，并注入依赖参数
    fn new(b: B) -> Self {
        println!("Creating AA instance");
        Self {
            _b: b,
            phantom: std::marker::PhantomData,
        }
    }
}
```

**使用场景**：
- 需要自定义构造逻辑
- 需要在构造时执行额外的初始化代码
- 结构体包含 PhantomData 或其他特殊字段

## 字段属性参考

框架提供了以下字段属性来控制注入行为：

### `#[inject(default)]`

使用 `Default::default()` 生成字段值。

```rust
#[derive(Inject)]
struct MyStruct {
    #[inject(default)]
    count: u8,  // 相当于 count: u8::default()
}

// Attribute 宏用法
#[inject]
impl MyStruct {
    fn new(#[default] count: u8) -> Self {
        Self { count }
    }
}
```

### `#[inject(instance)]`

从注入上下文中提取预先注入的实例。

**限制**：
- 在整个依赖树中只能出现一次
- 必须通过 `TypeFactory::add_instance()` 预先注入
- 如果实例不存在或被依赖超过一次，会产生编译错误

**注意**：对于具体类型字段，这个属性是**可选的**（框架会自动推断）

```rust
#[derive(Inject)]
struct UserService {
    config: Config,  // 不需要 #[inject(instance)]，框架自动推断
}
```

### `#[inject(instance_clone)]`

从注入上下文中获取实例的克隆，允许同一类型被多次依赖。

**特点**：
- 实例不会被移除，可以被多次依赖
- 字段类型必须实现 `Clone`
- 必须通过 `TypeFactory::add_instance()` 预先注入

**使用场景**：多个服务需要共享同一个配置对象或资源

```rust
#[derive(Inject)]
struct MyService {
    #[inject(instance_clone)]
    config: Config,  // 允许多个服务共享同一个 Config
}
```

## API 快速参考

### 派生宏

- `#[derive(Inject)]` - 为类型实现 `Inject` trait（Transient 生命周期）
- `#[derive(InjectSingleton)]` - 为类型实现 `InjectSingleton` trait（Singleton 生命周期）

### 属性宏

- `#[inject]` - 为 impl 块的 `new` 函数实现依赖注入
- `#[inject_singleton]` - 为 impl 块的 `new` 函数实现单例依赖注入

## 示例项目

查看 `examples/` 目录获取完整可运行的示例：

| 文件 | 说明 | 涵盖特性 |
|-----|------|---------|
| [`inject_derive.rs`](examples/inject_derive.rs) | 使用 derive 宏的完整应用示例 | Transient、Singleton、Instance 混合使用 |
| [`inject_attribute.rs`](examples/inject_attribute.rs) | 使用 attribute 宏自定义构造函数 | 自定义 new 函数、default 属性、instance_clone |

### 运行示例

```shell
# 运行 derive 宏示例
cargo run --example inject_derive

# 运行 attribute 宏示例
cargo run --example inject_attribute
```

## 常见问题

### Q: Instance 类型和 Singleton 类型有什么区别？

**A**:
- **Instance**：通过 `TypeFactory::add_instance()` 预先创建的外部实例
- **Singleton**：由框架管理，在同一个注入上下文中只创建一次的内部实例

### Q: 什么时候使用 `#[inject(instance_clone)]`？

**A**: 当你需要让多个服务共享同一个预先注入的实例时。例如，多个服务需要访问同一个配置对象。

### Q: 为什么 Singleton 需要 `Clone`？

**A**: 因为 Singleton 可能被依赖树的多个节点引用，通过 `Clone` 来实现共享。建议使用 `Arc` 包装共享状态。

### Q: 编译时报错 "instance not found" 怎么解决？

**A**: 确保你已通过 `TypeFactory::add_instance()` 注入了所有需要的具体类型实例。

## 性能特性

loso-inject 的设计理念是**零运行时开销**：

- ✅ **编译时解析**：所有依赖关系在编译期确定
- ✅ **无反射**：不使用任何运行时反射机制
- ✅ **无动态分发**：所有类型都是静态分发的
- ✅ **内联优化**：生成的代码可以被编译器优化和内联
- ✅ **零分配**：依赖注入过程本身不涉及堆分配

### 性能对比

与传统使用运行时反射的 DI 框架相比，loso-inject：
- 依赖注入开销：**0ns**（编译时完成）
- 二进制大小增加：**最小**（仅生成必要的构造代码）
- 启动时间：**无影响**
