// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

mod domain {
    pub struct Config {
        pub is_production: bool,
    }

    pub trait Service {
        fn run(&self);
    }
}

mod service {
    use loso_inject::Inject;

    use super::domain::Config;
    use super::domain::Service;

    pub trait Logger {
        fn log(&self, message: &str);
    }

    pub trait Counter {
        fn add_one(&self);
    }

    #[derive(Inject)]
    pub struct UserService<L: Logger, C> {
        config: Config, // 具体类型 → 从 Context 提取 Instance, 不需要实现 Inject
        logger: L,      // 泛型类型 → 调用 Inject 生成
        counter: C,
    }

    #[derive(Inject)]
    pub struct OrderService<L, C> {
        logger: L,
        counter: C,
    }

    impl<L, C> Service for UserService<L, C>
    where
        L: Logger,
        C: Counter,
    {
        fn run(&self) {
            if self.config.is_production {
                self.logger.log("Production mode UserService");
            } else {
                self.logger.log("Development mode UserService");
            }
            self.counter.add_one();
        }
    }

    impl<L, C> Service for OrderService<L, C>
    where
        L: Logger,
        C: Counter,
    {
        fn run(&self) {
            self.logger.log("OrderService +1");
            self.counter.add_one();
        }
    }
}

mod infrastructure {
    use std::sync::{Arc, atomic::AtomicU32};

    use loso_inject::{Inject, InjectSingleton};

    // 在同一个注入上下文中, 如果 ConsoleLogger 被多次依赖,则会生成多个实例
    #[derive(Inject)]
    pub struct ConsoleLogger;

    impl super::service::Logger for ConsoleLogger {
        fn log(&self, message: &str) {
            println!("{}", message);
        }
    }

    // 在同一个注入上下文中,CouterImpl 只会被构建一次
    #[derive(Clone, InjectSingleton)]
    pub struct CouterImpl {
        count: Arc<AtomicU32>,
    }

    impl super::service::Counter for CouterImpl {
        fn add_one(&self) {
            self.count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

mod run {
    use std::sync::{Arc, atomic::AtomicU32};

    use loso_inject::{Inject, TypeFactory};

    use crate::domain::Service;

    #[derive(Inject)]
    struct Controller<S1, S2> {
        service1: S1,
        service2: S2,
    }

    type UserService = super::service::UserService<
        super::infrastructure::ConsoleLogger,
        super::infrastructure::CouterImpl,
    >;
    type OrderService = super::service::OrderService<
        super::infrastructure::ConsoleLogger,
        super::infrastructure::CouterImpl,
    >;

    pub fn run_service() {
        let config = super::domain::Config {
            is_production: false,
        };
        let count = Arc::new(AtomicU32::new(1));
        let factory = TypeFactory::new()
            .add_instance(config)
            .add_instance(count.clone());

        let svc: Controller<UserService, OrderService> = factory.produce();

        svc.service1.run();
        svc.service2.run();
        assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 3);
    }
}

fn main() {
    run::run_service();
}
