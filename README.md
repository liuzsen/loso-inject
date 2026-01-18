# lolibaso-inject

一个基于 Rust 类型系统的编译时依赖注入框架，利用 HList 和类型级编程实现零运行时开销的依赖解析。

## 特性

- **编译时依赖解析**：所有依赖关系在编译期确定，无运行时反射开销
- **类型安全**：利用 Rust 的类型系统保证依赖注入的正确性
- **三种生命周期**：支持 Transient、Singleton 和 Instance 三种依赖生命周期
- **智能字段识别**：自动区分具体类型和泛型类型，采用不同的注入策略
- **零成本抽象**：基于 HList 的实现，编译后无额外性能损耗

## 安装

```toml
[dependencies]
lolibaso-inject = "0.1.0"
```

## 核心概念

### 字段注入规则

框架会根据字段类型自动选择注入策略：

1. **具体类型字段** - 从 Context 中提取预先注入的 Instance
2. **泛型类型字段** - 递归调用 `Inject` trait 生成实例
3. **`#[inject(default)]` 字段** - 使用 `Default::default()` 生成

### 生命周期

- **Transient**：注入中同一个类型每次被依赖都会生成一个新的实例
- **Singleton**：注入中同一个类型被依赖多次只会生成一个实例（需要实现 `Clone`）
- **Instance**：在注入 Context 中预先注入的实例

## 基本用法

使用 `#[derive(Inject)]` 为结构体自动实现依赖注入：

```rust
use lolibaso_inject::Inject;

mod service {
    pub trait Logger {
        fn log(&self, message: &str);
    }
    
    pub struct Config {
        pub is_production: bool,
    }
    
    #[derive(Inject)]
    pub struct UserService<L: Logger> { // 可以使用 trait bound
        config: Config,    // 具体类型 → 从 Context 提取 Instance
        logger: L,         // 泛型类型 → 调用 Inject 生成
    }
    
    impl<L: Logger> UserService<L> {
        pub fn run(&self) {
            if self.config.is_production {
                self.logger.log("Production mode");
            } else {
                self.logger.log("Development mode");
            }
        }
    }
}

mod infrastructure {
    use lolibaso_inject::Inject;

    #[derive(Inject)]
    pub struct ConsoleLogger;
    
    impl super::service::Logger for ConsoleLogger {
        fn log(&self, message: &str) {
            println!("{}", message);
        }
    }
}

mod controller {
    use lolibaso_inject::TypeFactory;
    
    type UserService = service::UserService<infrastructure::ConsoleLogger>;
    
    fn run_service() {
       let config = Config {
           is_production: false,
       };
       let factory = TypeFactory::new().add_instance(config);
       let svc = factory.produce();
       svc.run();
    }
}
```
