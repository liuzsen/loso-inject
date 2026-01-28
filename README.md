# loso-inject

一个基于 Rust 类型系统的编译时依赖注入框架

## 特性

- **编译时依赖解析**：所有依赖关系在编译期确定，零运行时开销
- **类型安全**：利用 Rust 的类型系统保证依赖注入的正确性
- **灵活的注入方式**：支持 derive 宏和 attribute 宏两种方式
- **多种生命周期管理**：支持 Transient、Singleton 和 Instance 三种生命周期

## 安装

```toml
[dependencies]
loso-inject = "0.1.0"
```

## 核心概念

### 依赖注入上下文 (TypeFactory)

`TypeFactory` 是依赖注入的核心容器，用于：
- 存储依赖树生成过程中的数据（如 Singleton 实例）
- 存储预先注入的 Instance 实例
- 通过 `produce()` 方法生成完整的依赖树

### 依赖注入机制

框架根据字段类型自动选择注入策略：

1. **具体类型（Instance）**
   - 如果字段是具体类型（如 `String`、`Config`），则从 `TypeFactory` 中提取预先注入的实例
   - 每个具体类型在整个依赖树中最多只能被依赖一次
   - 如果实例不存在或被依赖超过一次，会产生编译错误

2. **泛型类型（Transient/Singleton）**
   - 如果字段包含泛型参数，则调用 `T::inject()` 函数自动生成实例

### 生命周期管理

#### 1. Transient（瞬态）

使用 `#[derive(Inject)]` 标记的类型，每次被依赖时都会创建新实例。

```rust
#[derive(Inject)]
pub struct ConsoleLogger;
```

#### 2. Singleton（单例）

使用 `#[derive(InjectSingleton)]` 标记的类型，在同一个注入上下文中只会被实例化一次。


```rust
#[derive(Clone, InjectSingleton)]
pub struct CounterImpl {
    count: Arc<AtomicU32>,
}
```

**注意**：
- Singleton 不是全局唯一的实例，而是在一个注入上下文（依赖树）中唯一
- 必须实现 `Clone` trait，用于在依赖树中共享实例

#### 3. Instance（实例）

通过 `TypeFactory::add_instance()` 预先注入的具体类型实例。

```rust
let config = Config { is_production: false };
let factory = TypeFactory::new().add_instance(config);
```

## 使用方式

### 方式一：Derive 宏

最简单的使用方式，适用于标准的结构体：

```rust
use loso_inject::Inject;

#[derive(Inject)]
struct UserService<L> {
    config: Config,  // 具体类型 → 从 TypeFactory 提取 Instance
    logger: L,       // 泛型类型 → 调用 L::inject() 生成
}

#[derive(Inject)]
struct Logger;

// Instance 不需要 derive Inject
struct Config {
    is_production: bool,
}

fn main() {
    let factory = TypeFactory::new().add_instance(Config { is_production: false });
    let _svc: UserService<Logger> = factory.produce();
}
```

### 方式二：Attribute 宏

如果你想自定义构造函数

```rust
use loso_inject_macros::inject;

struct AA<B, D> {
    _b: B,
    phantom: std::marker::PhantomData<D>,
}

#[inject]
impl<B, D> AA<B, D> {
    fn new(b: B) -> Self {
        println!("new AA");
        Self {
            _b: b,
            phantom: std::marker::PhantomData,
        }
    }
}
```

## 可用的字段属性
- `#[inject(deault)]` 使用 Default::default() 生成
- `#[inject(instance)]` 在注入上下中提取实例，在整个依赖树中只能出现一次，如果没有预先注入，会报错 （对于一个具体类型，不必添加这个属性）
- `#[inject(instance_clone)]` 在注入上下文中获取实例，但不移除，可以被重复依赖，如果没有预先注入，会报错
```
#[derive(Inject)]
struct AA {
    #[inject(default)]
    b: u8,
}

// 也可以使用 attr macro
#[inject]
impl AA {
    fn new(#[default] b: u8) -> Self {
        Self { b }
    }
}
```


## 示例项目

查看 `examples/` 目录获取更多示例：

- `inject_derive.rs` - 使用 derive 宏的完整示例
- `inject_attribute.rs` - 使用 attribute 宏自定义构造函数
