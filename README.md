# lolibaso-inject

一个基于 Rust 类型系统的编译时依赖注入框架

## 特性

- **编译时依赖解析**：所有依赖关系在编译期确定，无运行时开销
- **类型安全**：利用 Rust 的类型系统保证依赖注入的正确性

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
