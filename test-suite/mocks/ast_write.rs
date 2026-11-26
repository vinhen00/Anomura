/// A macro that generates a public function. Before the two-pass architecture,
/// this function would be invisible to the mock system because macro expansion
/// hadn't happened yet at the point of API collection.
macro_rules! define_fn {
    ($name:ident, $ret:ty, $body:expr) =>
    { pub fn $name() -> $ret { $body } };
}

pub fn ref_param(x: &u32) -> () {
    let mock_id = context::MockId::new_fn(&"fns_ref_param".to_string());
    match context::run_mock::<(&u32,), ()>(mock_id, (x,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `ref_param`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub fn on_call_ref_param(condition: impl Fn(&&u32) -> bool + 'static,
    ret: impl Fn(&u32) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ref_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(&u32,)>(Box::new(move
                    |input: &(&u32,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for ref_param".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(&u32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(&u32,)>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_ref_param(condition:
        impl Fn(&&u32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(&u32) -> () + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_ref_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(&u32,)>(Box::new(move
                    |input: &(&u32,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(&u32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(&u32,),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_ref_param(seq_name: &str, index: usize,
    condition:
        impl Fn(&&u32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(&u32) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ref_param".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(&u32,)>(Box::new(move
                    |input: &(&u32,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(&u32,),
                ()>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

pub fn cons_param(x: std::boxed::Box<u32>) -> () {
    let mock_id = context::MockId::new_fn(&"fns_cons_param".to_string());
    match context::run_mock::<(std::boxed::Box<u32>,), ()>(mock_id, (x,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `cons_param`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateCons_param(pub context::Predicate);

pub struct ReturnCons_param(pub context::ReturnValDoublePointer);

impl ReturnCons_param {
    pub fn from_fn(closure: impl Fn(std::boxed::Box<u32>) -> () + 'static)
        -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(std::boxed::Box<u32>,),
                    ()>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateCons_param {
    pub fn from_fn(closure:
            impl Fn(&std::boxed::Box<u32>)
            -> context::errors::PredicateResult<()> + 'static) -> Self {
        let mock_id = context::MockId::new_fn("fns_cons_param");
        let cond =
            context::ConditionDoublePointer::from_fn::<(std::boxed::Box<u32>,)>(Box::new(move
                        |input: &(std::boxed::Box<u32>,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(std::boxed::Box<u32>,)>(&mock_id,
                cond))
    }
}

pub fn on_call_cons_param(condition:
        impl Fn(&std::boxed::Box<u32>) -> bool + 'static,
    ret: impl Fn(std::boxed::Box<u32>) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_cons_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(std::boxed::Box<u32>,)>(Box::new(move
                    |input: &(std::boxed::Box<u32>,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for cons_param".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(std::boxed::Box<u32>,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(std::boxed::Box<u32>,)>(&mock_id, cond, ret_ptr,
            None).unwrap();
}

pub fn expect_cons_param(condition:
        impl Fn(&std::boxed::Box<u32>)
        -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(std::boxed::Box<u32>) -> () + 'static,
    modifier: context::TimesModifier, checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_cons_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(std::boxed::Box<u32>,)>(Box::new(move
                    |input: &(std::boxed::Box<u32>,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(std::boxed::Box<u32>,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(std::boxed::Box<u32>,),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_cons_param(seq_name: &str, index: usize,
    condition:
        impl Fn(&std::boxed::Box<u32>)
        -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(std::boxed::Box<u32>) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_cons_param".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(std::boxed::Box<u32>,)>(Box::new(move
                    |input: &(std::boxed::Box<u32>,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(std::boxed::Box<u32>,),
                ()>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

pub struct ConsSelfStruct;

pub fn foreign() -> () {
    let mock_id = context::MockId::new_fn(&"fns_foreign".to_string());
    match context::run_mock::<(), ()>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `foreign`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateForeign(pub context::Predicate);

pub struct ReturnForeign(pub context::ReturnValDoublePointer);

impl ReturnForeign {
    pub fn from_fn(closure: impl Fn() -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| closure())))
    }
}

impl PredicateForeign {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_foreign");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_foreign(condition: impl Fn() -> bool + 'static,
    ret: impl Fn() -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_foreign".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for foreign".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                ()>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_foreign(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> () + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_foreign".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                ()>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_foreign(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_foreign".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                ()>(&mock_id, cond, Some(Box::new(move |()| ret())), seq_name,
            index, None).unwrap();
}

pub struct MockStruct {
    pub pubfield: u32,
    privfield: std::marker::PhantomData<u32>,
    _adt_mock_id: context::AdtMockId,
}

impl MockStruct {
    pub fn adt_mock_id(&self) -> context::AdtMockId { self._adt_mock_id }
}

pub fn ret_call_w_args(x: i16) -> i16 {
    let mock_id = context::MockId::new_fn(&"fns_ret_call_w_args".to_string());
    match context::run_mock::<(i16,), i16>(mock_id, (x,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `ret_call_w_args`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateRet_call_w_args(pub context::Predicate);

pub struct ReturnRet_call_w_args(pub context::ReturnValDoublePointer);

impl ReturnRet_call_w_args {
    pub fn from_fn(closure: impl Fn(i16) -> i16 + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(i16,),
                    i16>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateRet_call_w_args {
    pub fn from_fn(closure:
            impl Fn(&i16) -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_ret_call_w_args");
        let cond =
            context::ConditionDoublePointer::from_fn::<(i16,)>(Box::new(move
                        |input: &(i16,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(i16,)>(&mock_id, cond))
    }
}

pub fn on_call_ret_call_w_args(condition: impl Fn(&i16) -> bool + 'static,
    ret: impl Fn(i16) -> i16 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ret_call_w_args".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(i16,)>(Box::new(move
                    |input: &(i16,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for ret_call_w_args".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(i16,),
                i16>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(i16,)>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_ret_call_w_args(condition:
        impl Fn(&i16) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(i16) -> i16 + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_ret_call_w_args".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(i16,)>(Box::new(move
                    |input: &(i16,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(i16,),
                i16>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(i16,),
                i16>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_ret_call_w_args(seq_name: &str, index: usize,
    condition:
        impl Fn(&i16) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(i16) -> i16 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ret_call_w_args".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(i16,)>(Box::new(move
                    |input: &(i16,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(i16,),
                i16>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

pub struct Foo {
    pub x: u32,
}

pub struct NoDefaultStruct {
    pub value: std::string::String,
}

pub fn ret_param(x: &mut u32) -> () {
    let mock_id = context::MockId::new_fn(&"fns_ret_param".to_string());
    match context::run_mock::<(&mut u32,), ()>(mock_id, (x,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `ret_param`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub fn on_call_ret_param(condition: impl Fn(&&mut u32) -> bool + 'static,
    ret: impl Fn(&mut u32) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ret_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(&mut u32,)>(Box::new(move
                    |input: &(&mut u32,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for ret_param".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(&mut u32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(&mut u32,)>(&mock_id, cond, ret_ptr,
            None).unwrap();
}

pub fn expect_ret_param(condition:
        impl Fn(&&mut u32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(&mut u32) -> () + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_ret_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(&mut u32,)>(Box::new(move
                    |input: &(&mut u32,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(&mut u32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(&mut u32,),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_ret_param(seq_name: &str, index: usize,
    condition:
        impl Fn(&&mut u32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(&mut u32) -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_ret_param".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(&mut u32,)>(Box::new(move
                    |input: &(&mut u32,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(&mut u32,),
                ()>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

pub mod a {
    pub fn modules() -> u32 {
        let mock_id = context::MockId::new_fn(&"fns_a_modules".to_string());
        match context::run_mock::<(), u32>(mock_id, ()) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `modules`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub struct PredicateModules(pub context::Predicate);
    pub struct ReturnModules(pub context::ReturnValDoublePointer);
    impl ReturnModules {
        pub fn from_fn(closure: impl Fn() -> u32 + 'static) -> Self {
            Self(context::ReturnValDoublePointer::from_fn::<(),
                        u32>(Box::new(move |()| closure())))
        }
    }
    impl PredicateModules {
        pub fn from_fn(closure:
                impl Fn() -> context::errors::PredicateResult<()> + 'static)
            -> Self {
            let mock_id = context::MockId::new_fn("fns_a_modules");
            let cond =
                context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                            |input: &()| closure()));
            Self(context::Predicate::create_single::<()>(&mock_id, cond))
        }
    }
    pub fn on_call_modules(condition: impl Fn() -> bool + 'static,
        ret: impl Fn() -> u32 + 'static) {
        let mock_id = context::MockId::new_fn(&"fns_a_modules".to_string());
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()|
                        {
                            if condition() {
                                Ok(())
                            } else {
                                Err("on_call condition failed for modules".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(),
                    u32>(Box::new(move |()| ret()));
        context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
    }
    pub fn expect_modules(condition:
            impl Fn() -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn() -> u32 + 'static, modifier: context::TimesModifier,
        checkpoint: Option<&str>) {
        let mock_id = context::MockId::new_fn(&"fns_a_modules".to_string());
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| condition()));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(),
                    u32>(Box::new(move |()| ret()));
        context::add_expectation::<(),
                    u32>(&mock_id, cond, Some(ret_ptr),
                checkpoint.map(|s| context::CheckpointName(s.to_string())),
                modifier).unwrap();
    }
    pub fn sequence_modules(seq_name: &str, index: usize,
        condition:
            impl Fn() -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn() -> u32 + 'static) {
        let mock_id = context::MockId::new_fn(&"fns_a_modules".to_string());
        let _ = context::register_mock(&mock_id);
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| condition()));
        context::add_expectation_to_sequence::<(),
                    u32>(&mock_id, cond, Some(Box::new(move |()| ret())),
                seq_name, index, None).unwrap();
    }
    pub mod nested {
        pub struct Inner {
            pub value: i32,
        }
        pub fn deep_fn() -> &'static str {
            let mock_id =
                context::MockId::new_fn(&"fns_a_nested_deep_fn".to_string());
            match context::run_mock::<(), &'static str>(mock_id, ()) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `deep_fn`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
        pub struct PredicateDeep_fn(pub context::Predicate);
        pub struct ReturnDeep_fn(pub context::ReturnValDoublePointer);
        impl ReturnDeep_fn {
            pub fn from_fn(closure: impl Fn() -> &'static str + 'static)
                -> Self {
                Self(context::ReturnValDoublePointer::from_fn::<(),
                            &'static str>(Box::new(move |()| closure())))
            }
        }
        impl PredicateDeep_fn {
            pub fn from_fn(closure:
                    impl Fn() -> context::errors::PredicateResult<()> + 'static)
                -> Self {
                let mock_id = context::MockId::new_fn("fns_a_nested_deep_fn");
                let cond =
                    context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                                |input: &()| closure()));
                Self(context::Predicate::create_single::<()>(&mock_id, cond))
            }
        }
        pub fn on_call_deep_fn(condition: impl Fn() -> bool + 'static,
            ret: impl Fn() -> &'static str + 'static) {
            let mock_id =
                context::MockId::new_fn(&"fns_a_nested_deep_fn".to_string());
            let cond =
                context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                            |input: &()|
                            {
                                if condition() {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for deep_fn".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(),
                        &'static str>(Box::new(move |()| ret()));
            context::add_on_call::<()>(&mock_id, cond, ret_ptr,
                    None).unwrap();
        }
        pub fn expect_deep_fn(condition:
                impl Fn() -> context::errors::PredicateResult<()> + 'static,
            ret: impl Fn() -> &'static str + 'static,
            modifier: context::TimesModifier, checkpoint: Option<&str>) {
            let mock_id =
                context::MockId::new_fn(&"fns_a_nested_deep_fn".to_string());
            let cond =
                context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                            |input: &()| condition()));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(),
                        &'static str>(Box::new(move |()| ret()));
            context::add_expectation::<(),
                        &'static str>(&mock_id, cond, Some(ret_ptr),
                    checkpoint.map(|s| context::CheckpointName(s.to_string())),
                    modifier).unwrap();
        }
        pub fn sequence_deep_fn(seq_name: &str, index: usize,
            condition:
                impl Fn() -> context::errors::PredicateResult<()> + 'static,
            ret: impl Fn() -> &'static str + 'static) {
            let mock_id =
                context::MockId::new_fn(&"fns_a_nested_deep_fn".to_string());
            let _ = context::register_mock(&mock_id);
            let cond =
                context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                            |input: &()| condition()));
            context::add_expectation_to_sequence::<(),
                        &'static str>(&mock_id, cond,
                    Some(Box::new(move |()| ret())), seq_name, index,
                    None).unwrap();
        }
        impl Inner {
            pub fn new(value: i32) -> Inner {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "new");
                let slf: Self =
                    if context::contains_id(&mock_id) {
                        let public: PublicInner =
                            context::run_mock::<(i32,),
                                        PublicInner>(mock_id, (value,)).unwrap();
                        public.into()
                    } else { Self { value } };
                let _ =
                    context::register_mock(&context::MockId::new_adt_static("fns_a_nested_Inner",
                                "double"));
                let _ =
                    context::register_mock(&context::MockId::new_adt_static("fns_a_nested_Inner",
                                "tripple"));
                slf
            }
            pub fn double(&self) -> i32 {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "double");
                match context::run_mock::<(&Inner,), i32>(mock_id, (self,)) {
                    Ok(res) => res,
                    Err(e) =>
                        match e {
                            context::MockError::Other(e) =>
                                panic!("unexpected Error: {:?}", e),
                            context::MockError::PredicateError(e) =>
                                panic!("{:?}", e.0),
                            context::MockError::NoMatchingId =>
                                panic!("mock_crate: no mock registered for `double`"),
                            context::MockError::AlreadyRegistered => unreachable!(),
                        },
                }
            }
            pub fn tripple(&self) -> i32 {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "tripple");
                match context::run_mock::<(&Inner,), i32>(mock_id, (self,)) {
                    Ok(res) => res,
                    Err(e) =>
                        match e {
                            context::MockError::Other(e) =>
                                panic!("unexpected Error: {:?}", e),
                            context::MockError::PredicateError(e) =>
                                panic!("{:?}", e.0),
                            context::MockError::NoMatchingId =>
                                panic!("mock_crate: no mock registered for `tripple`"),
                            context::MockError::AlreadyRegistered => unreachable!(),
                        },
                }
            }
        }
        pub struct PublicInner {
            pub value: i32,
        }
        impl Into<Inner> for PublicInner {
            fn into(self) -> Inner { Inner { value: self.value } }
        }
        pub struct PredicateInnerNew(pub context::Predicate);
        pub struct ReturnInnerNew(pub context::ReturnValDoublePointer);
        impl ReturnInnerNew {
            pub fn from_fn(closure: impl Fn(i32) -> PublicInner + 'static)
                -> Self {
                Self(context::ReturnValDoublePointer::from_fn::<(i32,),
                            PublicInner>(Box::new(move |(_0,)| closure(_0))))
            }
        }
        impl PredicateInnerNew {
            pub fn from_fn(closure:
                    impl Fn(&i32) -> context::errors::PredicateResult<()> +
                    'static) -> Self {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "new");
                let cond =
                    context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                                |input: &(i32,)| closure(&input.0)));
                Self(context::Predicate::create_single::<(i32,)>(&mock_id,
                        cond))
            }
        }
        impl Inner {
            pub fn on_call_new(condition: impl Fn(&i32) -> bool + 'static,
                ret: impl Fn(i32) -> PublicInner + 'static) {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "new");
                let object_mock_id =
                    context::AdtId::new("fns_a_nested_Inner",
                        context::AdtIdNumber::default());
                let cond =
                    context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                                |input: &(i32,)|
                                {
                                    if condition(&input.0) {
                                        Ok(())
                                    } else { Err("on_call condition failed for new".into()) }
                                }));
                let ret_ptr =
                    context::ReturnValDoublePointer::from_fn::<(i32,),
                            PublicInner>(Box::new(move |(_0,)| ret(_0)));
                context::add_method_on_call::<(i32,)>(&object_mock_id, "new",
                        &mock_id, cond, ret_ptr, None).unwrap();
            }
        }
        impl Inner {
            pub fn on_call_double(condition:
                    impl Fn(&Inner) -> bool + 'static,
                ret: impl Fn(&Inner) -> i32 + 'static) {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "double");
                let object_mock_id =
                    context::AdtId::new("fns_a_nested_Inner",
                        context::AdtIdNumber::default());
                let cond =
                    context::ConditionDoublePointer::from_fn::<(&Inner,)>(Box::new(move
                                |input: &(&Inner,)|
                                {
                                    if condition(input.0) {
                                        Ok(())
                                    } else { Err("on_call condition failed for double".into()) }
                                }));
                let ret_ptr =
                    context::ReturnValDoublePointer::from_fn::<(&Inner,),
                            i32>(Box::new(move |(_self,)| ret(_self)));
                context::add_method_on_call::<(&Inner,)>(&object_mock_id,
                        "double", &mock_id, cond, ret_ptr, None).unwrap();
            }
        }
        impl Inner {
            pub fn on_call_tripple(condition:
                    impl Fn(&Inner) -> bool + 'static,
                ret: impl Fn(&Inner) -> i32 + 'static) {
                let mock_id =
                    context::MockId::new_adt_static("fns_a_nested_Inner",
                        "tripple");
                let object_mock_id =
                    context::AdtId::new("fns_a_nested_Inner",
                        context::AdtIdNumber::default());
                let cond =
                    context::ConditionDoublePointer::from_fn::<(&Inner,)>(Box::new(move
                                |input: &(&Inner,)|
                                {
                                    if condition(input.0) {
                                        Ok(())
                                    } else {
                                        Err("on_call condition failed for tripple".into())
                                    }
                                }));
                let ret_ptr =
                    context::ReturnValDoublePointer::from_fn::<(&Inner,),
                            i32>(Box::new(move |(_self,)| ret(_self)));
                context::add_method_on_call::<(&Inner,)>(&object_mock_id,
                        "tripple", &mock_id, cond, ret_ptr, None).unwrap();
            }
        }
    }
}

pub fn return_panic() -> () {
    let mock_id = context::MockId::new_fn(&"fns_return_panic".to_string());
    match context::run_mock::<(), ()>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `return_panic`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateReturn_panic(pub context::Predicate);

pub struct ReturnReturn_panic(pub context::ReturnValDoublePointer);

impl ReturnReturn_panic {
    pub fn from_fn(closure: impl Fn() -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| closure())))
    }
}

impl PredicateReturn_panic {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_return_panic");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_return_panic(condition: impl Fn() -> bool + 'static,
    ret: impl Fn() -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_return_panic".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for return_panic".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                ()>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_return_panic(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> () + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_return_panic".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                ()>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_return_panic(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> () + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_return_panic".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                ()>(&mock_id, cond, Some(Box::new(move |()| ret())), seq_name,
            index, None).unwrap();
}

pub enum Pattern { Okay, NotOkay, }

pub struct ClosureWrapper(pub std::boxed::Box<(dyn std::ops::Fn(u32) -> u32 +
    'static)>);

pub fn closure_param(f: ClosureWrapper) -> u32 {
    let mock_id = context::MockId::new_fn(&"fns_closure_param".to_string());
    match context::run_mock::<(ClosureWrapper,), u32>(mock_id, (f,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `closure_param`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateClosure_param(pub context::Predicate);

pub struct ReturnClosure_param(pub context::ReturnValDoublePointer);

impl ReturnClosure_param {
    pub fn from_fn(closure: impl Fn(ClosureWrapper) -> u32 + 'static)
        -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(ClosureWrapper,),
                    u32>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateClosure_param {
    pub fn from_fn(closure:
            impl Fn(&ClosureWrapper) -> context::errors::PredicateResult<()> +
            'static) -> Self {
        let mock_id = context::MockId::new_fn("fns_closure_param");
        let cond =
            context::ConditionDoublePointer::from_fn::<(ClosureWrapper,)>(Box::new(move
                        |input: &(ClosureWrapper,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(ClosureWrapper,)>(&mock_id,
                cond))
    }
}

pub fn on_call_closure_param(condition:
        impl Fn(&ClosureWrapper) -> bool + 'static,
    ret: impl Fn(ClosureWrapper) -> u32 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_closure_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(ClosureWrapper,)>(Box::new(move
                    |input: &(ClosureWrapper,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for closure_param".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(ClosureWrapper,),
                u32>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(ClosureWrapper,)>(&mock_id, cond, ret_ptr,
            None).unwrap();
}

pub fn expect_closure_param(condition:
        impl Fn(&ClosureWrapper) -> context::errors::PredicateResult<()> +
        'static, ret: impl Fn(ClosureWrapper) -> u32 + 'static,
    modifier: context::TimesModifier, checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_closure_param".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(ClosureWrapper,)>(Box::new(move
                    |input: &(ClosureWrapper,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(ClosureWrapper,),
                u32>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(ClosureWrapper,),
                u32>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_closure_param(seq_name: &str, index: usize,
    condition:
        impl Fn(&ClosureWrapper) -> context::errors::PredicateResult<()> +
        'static, ret: impl Fn(ClosureWrapper) -> u32 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_closure_param".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(ClosureWrapper,)>(Box::new(move
                    |input: &(ClosureWrapper,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(ClosureWrapper,),
                u32>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

pub fn match_combination(key: i32) -> () {
    let mock_id =
        context::MockId::new_fn(&"fns_match_combination".to_string());
    match context::run_mock::<(i32,), ()>(mock_id, (key,)) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `match_combination`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateMatch_combination(pub context::Predicate);

pub struct ReturnMatch_combination(pub context::ReturnValDoublePointer);

impl ReturnMatch_combination {
    pub fn from_fn(closure: impl Fn(i32) -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(i32,),
                    ()>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateMatch_combination {
    pub fn from_fn(closure:
            impl Fn(&i32) -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_match_combination");
        let cond =
            context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                        |input: &(i32,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(i32,)>(&mock_id, cond))
    }
}

pub fn on_call_match_combination(condition: impl Fn(&i32) -> bool + 'static,
    ret: impl Fn(i32) -> () + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_match_combination".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                    |input: &(i32,)|
                    {
                        if condition(&input.0) {
                            Ok(())
                        } else {
                            Err("on_call condition failed for match_combination".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(i32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_on_call::<(i32,)>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_match_combination(condition:
        impl Fn(&i32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(i32) -> () + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id =
        context::MockId::new_fn(&"fns_match_combination".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                    |input: &(i32,)| condition(&input.0)));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(i32,),
                ()>(Box::new(move |(_0,)| ret(_0)));
    context::add_expectation::<(i32,),
                ()>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_match_combination(seq_name: &str, index: usize,
    condition:
        impl Fn(&i32) -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn(i32) -> () + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_match_combination".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<(i32,)>(Box::new(move
                    |input: &(i32,)| condition(&input.0)));
    context::add_expectation_to_sequence::<(i32,),
                ()>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
            seq_name, index, None).unwrap();
}

trait InternalBehavior {}

pub trait Computable {
    fn compute(&self)
    -> u32;
}

pub fn macro_generated_add() -> u32 {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_add".to_string());
    match context::run_mock::<(), u32>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `macro_generated_add`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateMacro_generated_add(pub context::Predicate);

pub struct ReturnMacro_generated_add(pub context::ReturnValDoublePointer);

impl ReturnMacro_generated_add {
    pub fn from_fn(closure: impl Fn() -> u32 + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    u32>(Box::new(move |()| closure())))
    }
}

impl PredicateMacro_generated_add {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_macro_generated_add");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_macro_generated_add(condition: impl Fn() -> bool + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_add".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for macro_generated_add".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_macro_generated_add(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_add".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                u32>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_macro_generated_add(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_add".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                u32>(&mock_id, cond, Some(Box::new(move |()| ret())),
            seq_name, index, None).unwrap();
}

pub fn macro_generated_greeting() -> &'static str {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_greeting".to_string());
    match context::run_mock::<(), &'static str>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `macro_generated_greeting`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateMacro_generated_greeting(pub context::Predicate);

pub struct ReturnMacro_generated_greeting(pub context::ReturnValDoublePointer);

impl ReturnMacro_generated_greeting {
    pub fn from_fn(closure: impl Fn() -> &'static str + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    &'static str>(Box::new(move |()| closure())))
    }
}

impl PredicateMacro_generated_greeting {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_macro_generated_greeting");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_macro_generated_greeting(condition:
        impl Fn() -> bool + 'static,
    ret: impl Fn() -> &'static str + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_greeting".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for macro_generated_greeting".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                &'static str>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_macro_generated_greeting(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> &'static str + 'static,
    modifier: context::TimesModifier, checkpoint: Option<&str>) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_greeting".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                &'static str>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                &'static str>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_macro_generated_greeting(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> &'static str + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_macro_generated_greeting".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                &'static str>(&mock_id, cond, Some(Box::new(move |()| ret())),
            seq_name, index, None).unwrap();
}

pub struct Describable {
    pub label: std::string::String,
}

pub fn magic_number() -> u32 {
    let mock_id = context::MockId::new_fn(&"fns_magic_number".to_string());
    match context::run_mock::<(), u32>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `magic_number`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateMagic_number(pub context::Predicate);

pub struct ReturnMagic_number(pub context::ReturnValDoublePointer);

impl ReturnMagic_number {
    pub fn from_fn(closure: impl Fn() -> u32 + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    u32>(Box::new(move |()| closure())))
    }
}

impl PredicateMagic_number {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_magic_number");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_magic_number(condition: impl Fn() -> bool + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_magic_number".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for magic_number".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_magic_number(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id = context::MockId::new_fn(&"fns_magic_number".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                u32>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_magic_number(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id = context::MockId::new_fn(&"fns_magic_number".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                u32>(&mock_id, cond, Some(Box::new(move |()| ret())),
            seq_name, index, None).unwrap();
}

pub fn magic_number_doubled() -> u32 {
    let mock_id =
        context::MockId::new_fn(&"fns_magic_number_doubled".to_string());
    match context::run_mock::<(), u32>(mock_id, ()) {
        Ok(res) => res,
        Err(e) =>
            match e {
                context::MockError::Other(e) =>
                    panic!("unexpected Error: {:?}", e),
                context::MockError::PredicateError(e) => panic!("{:?}", e.0),
                context::MockError::NoMatchingId =>
                    panic!("mock_crate: no mock registered for `magic_number_doubled`"),
                context::MockError::AlreadyRegistered => unreachable!(),
            },
    }
}

pub struct PredicateMagic_number_doubled(pub context::Predicate);

pub struct ReturnMagic_number_doubled(pub context::ReturnValDoublePointer);

impl ReturnMagic_number_doubled {
    pub fn from_fn(closure: impl Fn() -> u32 + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    u32>(Box::new(move |()| closure())))
    }
}

impl PredicateMagic_number_doubled {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_fn("fns_magic_number_doubled");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

pub fn on_call_magic_number_doubled(condition: impl Fn() -> bool + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_magic_number_doubled".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()|
                    {
                        if condition() {
                            Ok(())
                        } else {
                            Err("on_call condition failed for magic_number_doubled".into())
                        }
                    }));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_on_call::<()>(&mock_id, cond, ret_ptr, None).unwrap();
}

pub fn expect_magic_number_doubled(condition:
        impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static, modifier: context::TimesModifier,
    checkpoint: Option<&str>) {
    let mock_id =
        context::MockId::new_fn(&"fns_magic_number_doubled".to_string());
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    let ret_ptr =
        context::ReturnValDoublePointer::from_fn::<(),
                u32>(Box::new(move |()| ret()));
    context::add_expectation::<(),
                u32>(&mock_id, cond, Some(ret_ptr),
            checkpoint.map(|s| context::CheckpointName(s.to_string())),
            modifier).unwrap();
}

pub fn sequence_magic_number_doubled(seq_name: &str, index: usize,
    condition: impl Fn() -> context::errors::PredicateResult<()> + 'static,
    ret: impl Fn() -> u32 + 'static) {
    let mock_id =
        context::MockId::new_fn(&"fns_magic_number_doubled".to_string());
    let _ = context::register_mock(&mock_id);
    let cond =
        context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                    |input: &()| condition()));
    context::add_expectation_to_sequence::<(),
                u32>(&mock_id, cond, Some(Box::new(move |()| ret())),
            seq_name, index, None).unwrap();
}

pub mod generics {
    pub fn transform<T: Clone>(value: T) -> T where T: Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_transform_{}",
                        std::any::type_name::<T>()));
        match context::run_mock::<(T,), T>(mock_id, (value,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `transform`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn on_call_transform<T: Clone>(condition:
            impl Fn(&T) -> bool + 'static, ret: impl Fn(T) -> T + 'static)
        where T: Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_transform_{}",
                        std::any::type_name::<T>()));
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for transform".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(T,),
                    T>(Box::new(move |(_0,)| ret(_0)));
        context::add_on_call::<(T,)>(&mock_id, cond, ret_ptr, None).unwrap();
    }
    pub fn expect_transform<T: Clone>(condition:
            impl Fn(&T) -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn(T) -> T + 'static, modifier: context::TimesModifier,
        checkpoint: Option<&str>) where T: Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_transform_{}",
                        std::any::type_name::<T>()));
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)| condition(&input.0)));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(T,),
                    T>(Box::new(move |(_0,)| ret(_0)));
        context::add_expectation::<(T,),
                    T>(&mock_id, cond, Some(ret_ptr),
                checkpoint.map(|s| context::CheckpointName(s.to_string())),
                modifier).unwrap();
    }
    pub fn sequence_transform<T: Clone>(seq_name: &str, index: usize,
        condition:
            impl Fn(&T) -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn(T) -> T + 'static) where T: Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_transform_{}",
                        std::any::type_name::<T>()));
        let _ = context::register_mock(&mock_id);
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)| condition(&input.0)));
        context::add_expectation_to_sequence::<(T,),
                    T>(&mock_id, cond, Some(Box::new(move |(_0,)| ret(_0))),
                seq_name, index, None).unwrap();
    }
    pub fn display_clone<T: std::fmt::Display + Clone>(value: T)
        -> std::string::String where T: std::fmt::Display + Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_display_clone_{}",
                        std::any::type_name::<T>()));
        match context::run_mock::<(T,),
                    std::string::String>(mock_id, (value,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `display_clone`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn on_call_display_clone<T: std::fmt::Display +
        Clone>(condition: impl Fn(&T) -> bool + 'static,
        ret: impl Fn(T) -> std::string::String + 'static) where
        T: std::fmt::Display + Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_display_clone_{}",
                        std::any::type_name::<T>()));
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for display_clone".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(T,),
                    std::string::String>(Box::new(move |(_0,)| ret(_0)));
        context::add_on_call::<(T,)>(&mock_id, cond, ret_ptr, None).unwrap();
    }
    pub fn expect_display_clone<T: std::fmt::Display +
        Clone>(condition:
            impl Fn(&T) -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn(T) -> std::string::String + 'static,
        modifier: context::TimesModifier, checkpoint: Option<&str>) where
        T: std::fmt::Display + Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_display_clone_{}",
                        std::any::type_name::<T>()));
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)| condition(&input.0)));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(T,),
                    std::string::String>(Box::new(move |(_0,)| ret(_0)));
        context::add_expectation::<(T,),
                    std::string::String>(&mock_id, cond, Some(ret_ptr),
                checkpoint.map(|s| context::CheckpointName(s.to_string())),
                modifier).unwrap();
    }
    pub fn sequence_display_clone<T: std::fmt::Display +
        Clone>(seq_name: &str, index: usize,
        condition:
            impl Fn(&T) -> context::errors::PredicateResult<()> + 'static,
        ret: impl Fn(T) -> std::string::String + 'static) where
        T: std::fmt::Display + Clone {
        let mock_id =
            context::MockId::new_fn(&format!("fns_generics_display_clone_{}",
                        std::any::type_name::<T>()));
        let _ = context::register_mock(&mock_id);
        let cond =
            context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                        |input: &(T,)| condition(&input.0)));
        context::add_expectation_to_sequence::<(T,),
                    std::string::String>(&mock_id, cond,
                Some(Box::new(move |(_0,)| ret(_0))), seq_name, index,
                None).unwrap();
    }
    pub struct Wrapper<T> {
        pub inner: T,
    }
    pub struct Pair<A, B> {
        pub first: A,
        pub second: B,
    }
    pub struct Bounded<T: Clone> where T: Clone {
        pub value: T,
    }
    pub struct WhereClauseStruct<T: std::fmt::Debug> where
        T: std::fmt::Debug {
        pub data: T,
    }
    pub struct Tracked<T: Default> where T: Default {
        pub value: T,
        _internal: std::marker::PhantomData<u32>,
        _adt_mock_id: context::AdtMockId,
    }
    impl<T: Default> Tracked<T> where T: Default {
        pub fn adt_mock_id(&self) -> context::AdtMockId { self._adt_mock_id }
    }
    pub enum MaybeOwned<T> { Owned(T), Empty, }
    pub enum TypedResult<T, E> {
        Ok {
            value: T,
        },
        Err {
            error: E,
        },
        Unknown,
    }
    pub trait Converter<T> {
        fn convert(&self)
        -> T;
    }
    pub trait BorrowView<'a> {
        fn view(&'a self)
        -> &'a str;
    }
    pub trait Named: std::fmt::Display {
        fn name(&self)
        -> &str;
    }
    pub struct AllPubTrackable {
        pub inner: Tracked<u32>,
        pub label: std::string::String,
    }
    impl AllPubTrackable {
        pub fn adt_mock_id(&self) -> context::AdtMockId {
            self.inner.adt_mock_id()
        }
    }
    pub struct MixedWrapper {
        pub tracked: Tracked<i32>,
        _secret: std::marker::PhantomData<u32>,
    }
    impl MixedWrapper {
        pub fn adt_mock_id(&self) -> context::AdtMockId {
            self.tracked.adt_mock_id()
        }
    }
    pub enum TrackedContainer {
        IntValue(Tracked<i32>),
        StringValue(Tracked<std::string::String>),
    }
    impl TrackedContainer {
        pub fn adt_mock_id(&self) -> context::AdtMockId {
            match self {
                TrackedContainer::IntValue(_trackable) =>
                    _trackable.adt_mock_id(),
                TrackedContainer::StringValue(_trackable) =>
                    _trackable.adt_mock_id(),
            }
        }
    }
    impl<T> Wrapper<T> {
        pub fn new(inner: T) -> Wrapper<T> {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Wrapper",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicWrapper<T> =
                        context::run_mock::<(T,),
                                    PublicWrapper<T>>(mock_id, (inner,)).unwrap();
                    public.into()
                } else { Self { inner } };
            let _ =
                context::register_mock(&context::MockId::new_adt_static("fns_generics_Wrapper",
                            "get"));
            let _ =
                context::register_mock(&context::MockId::new_adt_static("fns_generics_Wrapper",
                            "into_inner"));
            slf
        }
        pub fn get(&self) -> &T {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "get",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(&Wrapper<T>,), &T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `get`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
        pub fn into_inner(self) -> T {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "into_inner",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(Wrapper<T>,), T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `into_inner`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicWrapper<T> {
        pub inner: T,
    }
    impl<T> Into<Wrapper<T>> for PublicWrapper<T> {
        fn into(self) -> Wrapper<T> { Wrapper { inner: self.inner } }
    }
    impl<T> Wrapper<T> {
        pub fn on_call_new(condition: impl Fn(&T) -> bool + 'static,
            ret: impl Fn(T) -> PublicWrapper<T> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "new",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                            |input: &(T,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(T,),
                        PublicWrapper<T>>(Box::new(move |(_0,)| ret(_0)));
            context::add_method_on_call::<(T,)>(&object_mock_id, "new",
                    &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T> Wrapper<T> {
        pub fn on_call_get(condition: impl Fn(&Wrapper<T>) -> bool + 'static,
            ret: impl Fn(&Wrapper<T>) -> &T + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "get",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&Wrapper<T>,)>(Box::new(move
                            |input: &(&Wrapper<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for get".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&Wrapper<T>,),
                        &T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&Wrapper<T>,)>(&object_mock_id,
                    "get", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T> Wrapper<T> {
        pub fn on_call_into_inner(condition:
                impl Fn(&Wrapper<T>) -> bool + 'static,
            ret: impl Fn(Wrapper<T>) -> T + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "into_inner",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(Wrapper<T>,)>(Box::new(move
                            |input: &(Wrapper<T>,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for into_inner".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(Wrapper<T>,),
                        T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(Wrapper<T>,)>(&object_mock_id,
                    "into_inner", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: std::fmt::Display> Wrapper<T> where T: std::fmt::Display {
        pub fn display(&self) -> std::string::String {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "display",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(&Wrapper<T>,),
                        std::string::String>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `display`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    impl<T: std::fmt::Display> Wrapper<T> where T: std::fmt::Display {
        pub fn on_call_display(condition:
                impl Fn(&Wrapper<T>) -> bool + 'static,
            ret: impl Fn(&Wrapper<T>) -> std::string::String + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "display",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Wrapper",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&Wrapper<T>,)>(Box::new(move
                            |input: &(&Wrapper<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for display".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&Wrapper<T>,),
                        std::string::String>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&Wrapper<T>,)>(&object_mock_id,
                    "display", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<A, B> Pair<A, B> {
        pub fn new(first: A, second: B) -> Pair<A, B> {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Pair", "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicPair<A, B> =
                        context::run_mock::<(A, B),
                                    PublicPair<A, B>>(mock_id, (first, second)).unwrap();
                    public.into()
                } else { Self { first, second } };
            let _ =
                context::register_mock(&context::MockId::new_adt_static("fns_generics_Pair",
                            "swap"));
            slf
        }
        pub fn swap(self) -> Pair<B, A> {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Pair",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())),
                    &format!("{}{}", "swap",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())));
            match context::run_mock::<(Pair<A, B>,),
                        Pair<B, A>>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `swap`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicPair<A, B> {
        pub first: A,
        pub second: B,
    }
    impl<A, B> Into<Pair<A, B>> for PublicPair<A, B> {
        fn into(self) -> Pair<A, B> {
            Pair { first: self.first, second: self.second }
        }
    }
    impl<A, B> Pair<A, B> {
        pub fn on_call_new(condition: impl Fn(&A, &B) -> bool + 'static,
            ret: impl Fn(A, B) -> PublicPair<A, B> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Pair",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())),
                    &format!("{}{}", "new",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Pair",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(A,
                        B)>(Box::new(move |input: &(A, B)|
                            {
                                if condition(&input.0, &input.1) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(A, B),
                        PublicPair<A, B>>(Box::new(move |(_0, _1)| ret(_0, _1)));
            context::add_method_on_call::<(A,
                        B)>(&object_mock_id, "new", &mock_id, cond, ret_ptr,
                    None).unwrap();
        }
    }
    impl<A, B> Pair<A, B> {
        pub fn on_call_swap(condition: impl Fn(&Pair<A, B>) -> bool + 'static,
            ret: impl Fn(Pair<A, B>) -> Pair<B, A> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Pair",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())),
                    &format!("{}{}", "swap",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Pair",
                            format!("_{}_{}", std::any::type_name::<A>(),
                            std::any::type_name::<B>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(Pair<A,
                        B>,)>(Box::new(move |input: &(Pair<A, B>,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for swap".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(Pair<A, B>,),
                        Pair<B, A>>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(Pair<A,
                        B>,)>(&object_mock_id, "swap", &mock_id, cond, ret_ptr,
                    None).unwrap();
        }
    }
    impl<T: Clone> Bounded<T> where T: Clone {
        pub fn new(value: T) -> Bounded<T> {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Bounded",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicBounded<T> =
                        context::run_mock::<(T,),
                                    PublicBounded<T>>(mock_id, (value,)).unwrap();
                    public.into()
                } else { Self { value } };
            let _ =
                context::register_mock(&context::MockId::new_adt_static("fns_generics_Bounded",
                            "cloned"));
            slf
        }
        pub fn cloned(&self) -> T {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Bounded",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "cloned",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(&Bounded<T>,), T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `cloned`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicBounded<T: Clone> where T: Clone {
        pub value: T,
    }
    impl<T: Clone> Into<Bounded<T>> for PublicBounded<T> where T: Clone {
        fn into(self) -> Bounded<T> { Bounded { value: self.value } }
    }
    impl<T: Clone> Bounded<T> where T: Clone {
        pub fn on_call_new(condition: impl Fn(&T) -> bool + 'static,
            ret: impl Fn(T) -> PublicBounded<T> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Bounded",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "new",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Bounded",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                            |input: &(T,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(T,),
                        PublicBounded<T>>(Box::new(move |(_0,)| ret(_0)));
            context::add_method_on_call::<(T,)>(&object_mock_id, "new",
                    &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: Clone> Bounded<T> where T: Clone {
        pub fn on_call_cloned(condition:
                impl Fn(&Bounded<T>) -> bool + 'static,
            ret: impl Fn(&Bounded<T>) -> T + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Bounded",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "cloned",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Bounded",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&Bounded<T>,)>(Box::new(move
                            |input: &(&Bounded<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for cloned".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&Bounded<T>,),
                        T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&Bounded<T>,)>(&object_mock_id,
                    "cloned", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: std::fmt::Debug> WhereClauseStruct<T> where T: std::fmt::Debug {
        pub fn new(data: T) -> WhereClauseStruct<T> {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_WhereClauseStruct",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicWhereClauseStruct<T> =
                        context::run_mock::<(T,),
                                    PublicWhereClauseStruct<T>>(mock_id, (data,)).unwrap();
                    public.into()
                } else { Self { data } };
            let _ =
                context::register_mock(&context::MockId::new_adt_static("fns_generics_WhereClauseStruct",
                            "debug_str"));
            slf
        }
        pub fn debug_str(&self) -> std::string::String {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_WhereClauseStruct",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "debug_str",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(&WhereClauseStruct<T>,),
                        std::string::String>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `debug_str`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicWhereClauseStruct<T: std::fmt::Debug> where
        T: std::fmt::Debug {
        pub data: T,
    }
    impl<T: std::fmt::Debug> Into<WhereClauseStruct<T>> for
        PublicWhereClauseStruct<T> where T: std::fmt::Debug {
        fn into(self) -> WhereClauseStruct<T> {
            WhereClauseStruct { data: self.data }
        }
    }
    impl<T: std::fmt::Debug> WhereClauseStruct<T> where T: std::fmt::Debug {
        pub fn on_call_new(condition: impl Fn(&T) -> bool + 'static,
            ret: impl Fn(T) -> PublicWhereClauseStruct<T> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_WhereClauseStruct",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "new",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}",
                            "fns_generics_WhereClauseStruct",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                            |input: &(T,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(T,),
                        PublicWhereClauseStruct<T>>(Box::new(move |(_0,)| ret(_0)));
            context::add_method_on_call::<(T,)>(&object_mock_id, "new",
                    &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: std::fmt::Debug> WhereClauseStruct<T> where T: std::fmt::Debug {
        pub fn on_call_debug_str(condition:
                impl Fn(&WhereClauseStruct<T>) -> bool + 'static,
            ret:
                impl Fn(&WhereClauseStruct<T>) -> std::string::String +
                'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_WhereClauseStruct",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "debug_str",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}",
                            "fns_generics_WhereClauseStruct",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&WhereClauseStruct<T>,)>(Box::new(move
                            |input: &(&WhereClauseStruct<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for debug_str".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&WhereClauseStruct<T>,),
                        std::string::String>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&WhereClauseStruct<T>,)>(&object_mock_id,
                    "debug_str", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: Default> Tracked<T> where T: Default {
        pub fn new(value: T) -> Tracked<T> {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Tracked",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicTracked<T> =
                        context::run_mock::<(T,),
                                    PublicTracked<T>>(mock_id, (value,)).unwrap();
                    public.into()
                } else {
                    Self {
                        value,
                        _internal: std::marker::PhantomData,
                        _adt_mock_id: context::new_id(),
                    }
                };
            let _ =
                context::register_mock(&context::MockId::new_adt_instance("fns_generics_Tracked",
                            "get_value", slf.adt_mock_id()));
            let _ =
                context::register_mock(&context::MockId::new_adt_instance("fns_generics_Tracked",
                            "take", slf.adt_mock_id()));
            slf
        }
        pub fn get_value(&self) -> &T {
            let mock_id =
                context::MockId::new_adt_instance(&format!("{}{}",
                            "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "get_value",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            match context::run_mock::<(&Tracked<T>,), &T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `get_value`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
        pub fn take(self) -> T {
            let mock_id =
                context::MockId::new_adt_instance(&format!("{}{}",
                            "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "take",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            match context::run_mock::<(Tracked<T>,), T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `take`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicTracked<T: Default> where T: Default {
        pub value: T,
    }
    impl<T: Default> Into<Tracked<T>> for PublicTracked<T> where T: Default {
        fn into(self) -> Tracked<T> {
            Tracked {
                value: self.value,
                _internal: std::marker::PhantomData,
                _adt_mock_id: context::new_id(),
            }
        }
    }
    impl<T: Default> Tracked<T> where T: Default {
        pub fn on_call_new(condition: impl Fn(&T) -> bool + 'static,
            ret: impl Fn(T) -> PublicTracked<T> + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "new",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(T,)>(Box::new(move
                            |input: &(T,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(T,),
                        PublicTracked<T>>(Box::new(move |(_0,)| ret(_0)));
            context::add_method_on_call::<(T,)>(&object_mock_id, "new",
                    &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: Default> Tracked<T> where T: Default {
        pub fn on_call_get_value(&self,
            condition: impl Fn(&Tracked<T>) -> bool + 'static,
            ret: impl Fn(&Tracked<T>) -> &T + 'static) {
            let mock_id =
                context::MockId::new_adt_instance(&format!("{}{}",
                            "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "get_value",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&Tracked<T>,)>(Box::new(move
                            |input: &(&Tracked<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for get_value".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&Tracked<T>,),
                        &T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&Tracked<T>,)>(&object_mock_id,
                    "get_value", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T: Default> Tracked<T> where T: Default {
        pub fn on_call_take(&self,
            condition: impl Fn(&Tracked<T>) -> bool + 'static,
            ret: impl Fn(Tracked<T>) -> T + 'static) {
            let mock_id =
                context::MockId::new_adt_instance(&format!("{}{}",
                            "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "take",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new(&format!("{}{}", "fns_generics_Tracked",
                            format!("_{}", std::any::type_name::<T>())),
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(Tracked<T>,)>(Box::new(move
                            |input: &(Tracked<T>,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for take".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(Tracked<T>,),
                        T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(Tracked<T>,)>(&object_mock_id,
                    "take", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T> MaybeOwned<T> {
        pub fn is_empty(&self) -> bool {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "is_empty",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(&MaybeOwned<T>,),
                        bool>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `is_empty`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
        pub fn unwrap(self) -> T {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "unwrap",
                            format!("_{}", std::any::type_name::<T>())));
            match context::run_mock::<(MaybeOwned<T>,), T>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `unwrap`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    impl<T> MaybeOwned<T> {
        pub fn on_call_is_empty(condition:
                impl Fn(&MaybeOwned<T>) -> bool + 'static,
            ret: impl Fn(&MaybeOwned<T>) -> bool + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "is_empty",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&MaybeOwned<T>,)>(Box::new(move
                            |input: &(&MaybeOwned<T>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for is_empty".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&MaybeOwned<T>,),
                        bool>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&MaybeOwned<T>,)>(&object_mock_id,
                    "is_empty", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl<T> MaybeOwned<T> {
        pub fn on_call_unwrap(condition:
                impl Fn(&MaybeOwned<T>) -> bool + 'static,
            ret: impl Fn(MaybeOwned<T>) -> T + 'static) {
            let mock_id =
                context::MockId::new_adt_static(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    &format!("{}{}", "unwrap",
                            format!("_{}", std::any::type_name::<T>())));
            let object_mock_id =
                context::AdtId::new(&format!("{}{}",
                            "fns_generics_MaybeOwned",
                            format!("_{}", std::any::type_name::<T>())),
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(MaybeOwned<T>,)>(Box::new(move
                            |input: &(MaybeOwned<T>,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for unwrap".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(MaybeOwned<T>,),
                        T>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(MaybeOwned<T>,)>(&object_mock_id,
                    "unwrap", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl Converter<std::string::String> for Wrapper<u32> {
        fn convert(&self) -> std::string::String {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Wrapper",
                    "convert");
            match context::run_mock::<(&Wrapper<u32>,),
                        std::string::String>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `convert`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    impl Wrapper<u32> {
        pub fn on_call_convert(condition:
                impl Fn(&Wrapper<u32>) -> bool + 'static,
            ret: impl Fn(&Wrapper<u32>) -> std::string::String + 'static) {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_Wrapper",
                    "convert");
            let object_mock_id =
                context::AdtId::new("fns_generics_Wrapper",
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&Wrapper<u32>,)>(Box::new(move
                            |input: &(&Wrapper<u32>,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for convert".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&Wrapper<u32>,),
                        std::string::String>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&Wrapper<u32>,)>(&object_mock_id,
                    "convert", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl AllPubTrackable {
        pub fn new(inner: Tracked<u32>, label: std::string::String)
            -> AllPubTrackable {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_AllPubTrackable",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicAllPubTrackable =
                        context::run_mock::<(Tracked<u32>, std::string::String),
                                    PublicAllPubTrackable>(mock_id, (inner, label)).unwrap();
                    public.into()
                } else { Self { inner, label } };
            let _ =
                context::register_mock(&context::MockId::new_adt_instance("fns_generics_AllPubTrackable",
                            "get_label", slf.adt_mock_id()));
            slf
        }
        pub fn get_label(&self) -> &str {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_AllPubTrackable",
                    "get_label", self.adt_mock_id());
            match context::run_mock::<(&AllPubTrackable,),
                        &str>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `get_label`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicAllPubTrackable {
        pub inner: Tracked<u32>,
        pub label: std::string::String,
    }
    impl Into<AllPubTrackable> for PublicAllPubTrackable {
        fn into(self) -> AllPubTrackable {
            AllPubTrackable { inner: self.inner, label: self.label }
        }
    }
    pub struct PredicateAllPubTrackableNew(pub context::Predicate);
    pub struct ReturnAllPubTrackableNew(pub context::ReturnValDoublePointer);
    impl ReturnAllPubTrackableNew {
        pub fn from_fn(closure:
                impl Fn(Tracked<u32>, std::string::String)
                -> PublicAllPubTrackable + 'static) -> Self {
            Self(context::ReturnValDoublePointer::from_fn::<(Tracked<u32>,
                        std::string::String),
                        PublicAllPubTrackable>(Box::new(move |(_0, _1)|
                            closure(_0, _1))))
        }
    }
    impl PredicateAllPubTrackableNew {
        pub fn from_fn(closure:
                impl Fn(&Tracked<u32>, &std::string::String)
                -> context::errors::PredicateResult<()> + 'static) -> Self {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_AllPubTrackable",
                    "new");
            let cond =
                context::ConditionDoublePointer::from_fn::<(Tracked<u32>,
                        std::string::String)>(Box::new(move
                            |input: &(Tracked<u32>, std::string::String)|
                            closure(&input.0, &input.1)));
            Self(context::Predicate::create_single::<(Tracked<u32>,
                        std::string::String)>(&mock_id, cond))
        }
    }
    impl AllPubTrackable {
        pub fn on_call_new(condition:
                impl Fn(&Tracked<u32>, &std::string::String) -> bool +
                'static,
            ret:
                impl Fn(Tracked<u32>, std::string::String)
                -> PublicAllPubTrackable + 'static) {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_AllPubTrackable",
                    "new");
            let object_mock_id =
                context::AdtId::new("fns_generics_AllPubTrackable",
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(Tracked<u32>,
                        std::string::String)>(Box::new(move
                            |input: &(Tracked<u32>, std::string::String)|
                            {
                                if condition(&input.0, &input.1) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(Tracked<u32>,
                        std::string::String),
                        PublicAllPubTrackable>(Box::new(move |(_0, _1)|
                            ret(_0, _1)));
            context::add_method_on_call::<(Tracked<u32>,
                        std::string::String)>(&object_mock_id, "new", &mock_id,
                    cond, ret_ptr, None).unwrap();
        }
    }
    impl AllPubTrackable {
        pub fn on_call_get_label(&self,
            condition: impl Fn(&AllPubTrackable) -> bool + 'static,
            ret: impl Fn(&AllPubTrackable) -> &str + 'static) {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_AllPubTrackable",
                    "get_label", self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new("fns_generics_AllPubTrackable",
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&AllPubTrackable,)>(Box::new(move
                            |input: &(&AllPubTrackable,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for get_label".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&AllPubTrackable,),
                        &str>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&AllPubTrackable,)>(&object_mock_id,
                    "get_label", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl MixedWrapper {
        pub fn new(tracked: Tracked<i32>) -> MixedWrapper {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_MixedWrapper",
                    "new");
            let slf: Self =
                if context::contains_id(&mock_id) {
                    let public: PublicMixedWrapper =
                        context::run_mock::<(Tracked<i32>,),
                                    PublicMixedWrapper>(mock_id, (tracked,)).unwrap();
                    public.into()
                } else {
                    Self { tracked, _secret: std::marker::PhantomData }
                };
            let _ =
                context::register_mock(&context::MockId::new_adt_instance("fns_generics_MixedWrapper",
                            "get_secret", slf.adt_mock_id()));
            slf
        }
        pub fn get_secret(&self) -> u32 {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_MixedWrapper",
                    "get_secret", self.adt_mock_id());
            match context::run_mock::<(&MixedWrapper,), u32>(mock_id, (self,))
                {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `get_secret`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    pub struct PublicMixedWrapper {
        pub tracked: Tracked<i32>,
    }
    impl Into<MixedWrapper> for PublicMixedWrapper {
        fn into(self) -> MixedWrapper {
            MixedWrapper {
                tracked: self.tracked,
                _secret: std::marker::PhantomData,
            }
        }
    }
    pub struct PredicateMixedWrapperNew(pub context::Predicate);
    pub struct ReturnMixedWrapperNew(pub context::ReturnValDoublePointer);
    impl ReturnMixedWrapperNew {
        pub fn from_fn(closure:
                impl Fn(Tracked<i32>) -> PublicMixedWrapper + 'static)
            -> Self {
            Self(context::ReturnValDoublePointer::from_fn::<(Tracked<i32>,),
                        PublicMixedWrapper>(Box::new(move |(_0,)| closure(_0))))
        }
    }
    impl PredicateMixedWrapperNew {
        pub fn from_fn(closure:
                impl Fn(&Tracked<i32>)
                -> context::errors::PredicateResult<()> + 'static) -> Self {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_MixedWrapper",
                    "new");
            let cond =
                context::ConditionDoublePointer::from_fn::<(Tracked<i32>,)>(Box::new(move
                            |input: &(Tracked<i32>,)| closure(&input.0)));
            Self(context::Predicate::create_single::<(Tracked<i32>,)>(&mock_id,
                    cond))
        }
    }
    impl MixedWrapper {
        pub fn on_call_new(condition:
                impl Fn(&Tracked<i32>) -> bool + 'static,
            ret: impl Fn(Tracked<i32>) -> PublicMixedWrapper + 'static) {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_MixedWrapper",
                    "new");
            let object_mock_id =
                context::AdtId::new("fns_generics_MixedWrapper",
                    context::AdtIdNumber::default());
            let cond =
                context::ConditionDoublePointer::from_fn::<(Tracked<i32>,)>(Box::new(move
                            |input: &(Tracked<i32>,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else { Err("on_call condition failed for new".into()) }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(Tracked<i32>,),
                        PublicMixedWrapper>(Box::new(move |(_0,)| ret(_0)));
            context::add_method_on_call::<(Tracked<i32>,)>(&object_mock_id,
                    "new", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl MixedWrapper {
        pub fn on_call_get_secret(&self,
            condition: impl Fn(&MixedWrapper) -> bool + 'static,
            ret: impl Fn(&MixedWrapper) -> u32 + 'static) {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_MixedWrapper",
                    "get_secret", self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new("fns_generics_MixedWrapper",
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&MixedWrapper,)>(Box::new(move
                            |input: &(&MixedWrapper,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for get_secret".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&MixedWrapper,),
                        u32>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&MixedWrapper,)>(&object_mock_id,
                    "get_secret", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    impl TrackedContainer {
        pub fn describe(&self) -> std::string::String {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_TrackedContainer",
                    "describe", self.adt_mock_id());
            match context::run_mock::<(&TrackedContainer,),
                        std::string::String>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `describe`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
        pub fn into_i32(self) -> std::option::Option<i32> {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_TrackedContainer",
                    "into_i32", self.adt_mock_id());
            match context::run_mock::<(TrackedContainer,),
                        std::option::Option<i32>>(mock_id, (self,)) {
                Ok(res) => res,
                Err(e) =>
                    match e {
                        context::MockError::Other(e) =>
                            panic!("unexpected Error: {:?}", e),
                        context::MockError::PredicateError(e) =>
                            panic!("{:?}", e.0),
                        context::MockError::NoMatchingId =>
                            panic!("mock_crate: no mock registered for `into_i32`"),
                        context::MockError::AlreadyRegistered => unreachable!(),
                    },
            }
        }
    }
    impl TrackedContainer {
        pub fn on_call_describe(&self,
            condition: impl Fn(&TrackedContainer) -> bool + 'static,
            ret:
                impl Fn(&TrackedContainer) -> std::string::String + 'static) {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_TrackedContainer",
                    "describe", self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new("fns_generics_TrackedContainer",
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(&TrackedContainer,)>(Box::new(move
                            |input: &(&TrackedContainer,)|
                            {
                                if condition(input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for describe".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(&TrackedContainer,),
                        std::string::String>(Box::new(move |(_self,)| ret(_self)));
            context::add_method_on_call::<(&TrackedContainer,)>(&object_mock_id,
                    "describe", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
    pub struct PredicateTrackedContainerInto_i32(pub context::Predicate);
    pub struct ReturnTrackedContainerInto_i32(pub context::ReturnValDoublePointer);
    impl ReturnTrackedContainerInto_i32 {
        pub fn from_fn(closure:
                impl Fn(TrackedContainer) -> std::option::Option<i32> +
                'static) -> Self {
            Self(context::ReturnValDoublePointer::from_fn::<(TrackedContainer,),
                        std::option::Option<i32>>(Box::new(move |(_self,)|
                            closure(_self))))
        }
    }
    impl PredicateTrackedContainerInto_i32 {
        pub fn from_fn(closure:
                impl Fn(&TrackedContainer)
                -> context::errors::PredicateResult<()> + 'static) -> Self {
            let mock_id =
                context::MockId::new_adt_static("fns_generics_TrackedContainer",
                    "into_i32");
            let cond =
                context::ConditionDoublePointer::from_fn::<(TrackedContainer,)>(Box::new(move
                            |input: &(TrackedContainer,)| closure(&input.0)));
            Self(context::Predicate::create_single::<(TrackedContainer,)>(&mock_id,
                    cond))
        }
    }
    impl TrackedContainer {
        pub fn on_call_into_i32(&self,
            condition: impl Fn(&TrackedContainer) -> bool + 'static,
            ret:
                impl Fn(TrackedContainer) -> std::option::Option<i32> +
                'static) {
            let mock_id =
                context::MockId::new_adt_instance("fns_generics_TrackedContainer",
                    "into_i32", self.adt_mock_id());
            let object_mock_id =
                context::AdtId::new("fns_generics_TrackedContainer",
                    self.adt_mock_id());
            let cond =
                context::ConditionDoublePointer::from_fn::<(TrackedContainer,)>(Box::new(move
                            |input: &(TrackedContainer,)|
                            {
                                if condition(&input.0) {
                                    Ok(())
                                } else {
                                    Err("on_call condition failed for into_i32".into())
                                }
                            }));
            let ret_ptr =
                context::ReturnValDoublePointer::from_fn::<(TrackedContainer,),
                        std::option::Option<i32>>(Box::new(move |(_self,)|
                            ret(_self)));
            context::add_method_on_call::<(TrackedContainer,)>(&object_mock_id,
                    "into_i32", &mock_id, cond, ret_ptr, None).unwrap();
        }
    }
}

impl ConsSelfStruct {
    pub fn consume_self(self) -> () {
        let mock_id =
            context::MockId::new_adt_static("fns_ConsSelfStruct",
                "consume_self");
        match context::run_mock::<(ConsSelfStruct,), ()>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `consume_self`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

pub struct PredicateConsSelfStructConsume_self(pub context::Predicate);

pub struct ReturnConsSelfStructConsume_self(pub context::ReturnValDoublePointer);

impl ReturnConsSelfStructConsume_self {
    pub fn from_fn(closure: impl Fn(ConsSelfStruct) -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(ConsSelfStruct,),
                    ()>(Box::new(move |(_self,)| closure(_self))))
    }
}

impl PredicateConsSelfStructConsume_self {
    pub fn from_fn(closure:
            impl Fn(&ConsSelfStruct) -> context::errors::PredicateResult<()> +
            'static) -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_ConsSelfStruct",
                "consume_self");
        let cond =
            context::ConditionDoublePointer::from_fn::<(ConsSelfStruct,)>(Box::new(move
                        |input: &(ConsSelfStruct,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(ConsSelfStruct,)>(&mock_id,
                cond))
    }
}

impl ConsSelfStruct {
    pub fn on_call_consume_self(condition:
            impl Fn(&ConsSelfStruct) -> bool + 'static,
        ret: impl Fn(ConsSelfStruct) -> () + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_ConsSelfStruct",
                "consume_self");
        let object_mock_id =
            context::AdtId::new("fns_ConsSelfStruct",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(ConsSelfStruct,)>(Box::new(move
                        |input: &(ConsSelfStruct,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for consume_self".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(ConsSelfStruct,),
                    ()>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(ConsSelfStruct,)>(&object_mock_id,
                "consume_self", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl MockStruct {
    pub fn new(name: u32) -> MockStruct {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "new");
        let slf: Self =
            if context::contains_id(&mock_id) {
                let public: PublicMockStruct =
                    context::run_mock::<(u32,),
                                PublicMockStruct>(mock_id, (name,)).unwrap();
                public.into()
            } else {
                Self {
                    pubfield: Default::default(),
                    privfield: std::marker::PhantomData,
                    _adt_mock_id: context::new_id(),
                }
            };
        let _ =
            context::register_mock(&context::MockId::new_adt_instance("fns_MockStruct",
                        "get_value", slf.adt_mock_id()));
        let _ =
            context::register_mock(&context::MockId::new_adt_instance("fns_MockStruct",
                        "private_helper", slf.adt_mock_id()));
        slf
    }
    pub fn foo() -> () {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "foo");
        match context::run_mock::<(), ()>(mock_id, ()) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `foo`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn get_value(&self) -> u32 {
        let mock_id =
            context::MockId::new_adt_instance("fns_MockStruct", "get_value",
                self.adt_mock_id());
        match context::run_mock::<(&MockStruct,), u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `get_value`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn private_helper(&self) -> u32 {
        let mock_id =
            context::MockId::new_adt_instance("fns_MockStruct",
                "private_helper", self.adt_mock_id());
        match context::run_mock::<(&MockStruct,), u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `private_helper`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

pub struct PublicMockStruct {
    pub pubfield: u32,
}

impl Into<MockStruct> for PublicMockStruct {
    fn into(self) -> MockStruct {
        MockStruct {
            pubfield: self.pubfield,
            privfield: std::marker::PhantomData,
            _adt_mock_id: context::new_id(),
        }
    }
}

pub struct PredicateMockStructNew(pub context::Predicate);

pub struct ReturnMockStructNew(pub context::ReturnValDoublePointer);

impl ReturnMockStructNew {
    pub fn from_fn(closure: impl Fn(u32) -> PublicMockStruct + 'static)
        -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(u32,),
                    PublicMockStruct>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateMockStructNew {
    pub fn from_fn(closure:
            impl Fn(&u32) -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "new");
        let cond =
            context::ConditionDoublePointer::from_fn::<(u32,)>(Box::new(move
                        |input: &(u32,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(u32,)>(&mock_id, cond))
    }
}

impl MockStruct {
    pub fn on_call_new(condition: impl Fn(&u32) -> bool + 'static,
        ret: impl Fn(u32) -> PublicMockStruct + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "new");
        let object_mock_id =
            context::AdtId::new("fns_MockStruct",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(u32,)>(Box::new(move
                        |input: &(u32,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else { Err("on_call condition failed for new".into()) }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(u32,),
                    PublicMockStruct>(Box::new(move |(_0,)| ret(_0)));
        context::add_method_on_call::<(u32,)>(&object_mock_id, "new",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

pub struct PredicateMockStructFoo(pub context::Predicate);

pub struct ReturnMockStructFoo(pub context::ReturnValDoublePointer);

impl ReturnMockStructFoo {
    pub fn from_fn(closure: impl Fn() -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| closure())))
    }
}

impl PredicateMockStructFoo {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "foo");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

impl MockStruct {
    pub fn on_call_foo(condition: impl Fn() -> bool + 'static,
        ret: impl Fn() -> () + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_MockStruct", "foo");
        let object_mock_id =
            context::AdtId::new("fns_MockStruct",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()|
                        {
                            if condition() {
                                Ok(())
                            } else { Err("on_call condition failed for foo".into()) }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| ret()));
        context::add_method_on_call::<()>(&object_mock_id, "foo", &mock_id,
                cond, ret_ptr, None).unwrap();
    }
}

impl MockStruct {
    pub fn on_call_get_value(&self,
        condition: impl Fn(&MockStruct) -> bool + 'static,
        ret: impl Fn(&MockStruct) -> u32 + 'static) {
        let mock_id =
            context::MockId::new_adt_instance("fns_MockStruct", "get_value",
                self.adt_mock_id());
        let object_mock_id =
            context::AdtId::new("fns_MockStruct", self.adt_mock_id());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&MockStruct,)>(Box::new(move
                        |input: &(&MockStruct,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for get_value".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&MockStruct,),
                    u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&MockStruct,)>(&object_mock_id,
                "get_value", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl MockStruct {
    pub fn on_call_private_helper(&self,
        condition: impl Fn(&MockStruct) -> bool + 'static,
        ret: impl Fn(&MockStruct) -> u32 + 'static) {
        let mock_id =
            context::MockId::new_adt_instance("fns_MockStruct",
                "private_helper", self.adt_mock_id());
        let object_mock_id =
            context::AdtId::new("fns_MockStruct", self.adt_mock_id());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&MockStruct,)>(Box::new(move
                        |input: &(&MockStruct,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for private_helper".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&MockStruct,),
                    u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&MockStruct,)>(&object_mock_id,
                "private_helper", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl Foo {
    pub fn ret_ref(&self) -> &u32 {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "ret_ref");
        match context::run_mock::<(&Foo,), &u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `ret_ref`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn ret_mut_ref(&mut self) -> &mut u32 {
        let mock_id =
            context::MockId::new_adt_static("fns_Foo", "ret_mut_ref");
        match context::run_mock::<(&mut Foo,), &mut u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `ret_mut_ref`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn ret_owned() -> Foo {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "ret_owned");
        let slf: Self =
            if context::contains_id(&mock_id) {
                let public: PublicFoo =
                    context::run_mock::<(), PublicFoo>(mock_id, ()).unwrap();
                public.into()
            } else { Self { x: Default::default() } };
        let _ =
            context::register_mock(&context::MockId::new_adt_static("fns_Foo",
                        "ret_ref"));
        let _ =
            context::register_mock(&context::MockId::new_adt_static("fns_Foo",
                        "ret_mut_ref"));
        let _ =
            context::register_mock(&context::MockId::new_adt_static("fns_Foo",
                        "fallback"));
        slf
    }
    pub fn static_method() -> () {
        let mock_id =
            context::MockId::new_adt_static("fns_Foo", "static_method");
        match context::run_mock::<(), ()>(mock_id, ()) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `static_method`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
    pub fn fallback(&self) -> u32 {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "fallback");
        match context::run_mock::<(&Foo,), u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `fallback`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

pub struct PublicFoo {
    pub x: u32,
}

impl Into<Foo> for PublicFoo {
    fn into(self) -> Foo { Foo { x: self.x } }
}

impl Foo {
    pub fn on_call_ret_ref(condition: impl Fn(&Foo) -> bool + 'static,
        ret: impl Fn(&Foo) -> &u32 + 'static) {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "ret_ref");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&Foo,)>(Box::new(move
                        |input: &(&Foo,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for ret_ref".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&Foo,),
                    &u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&Foo,)>(&object_mock_id, "ret_ref",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl Foo {
    pub fn on_call_ret_mut_ref(condition: impl Fn(&Foo) -> bool + 'static,
        ret: impl Fn(&mut Foo) -> &mut u32 + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_Foo", "ret_mut_ref");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&mut Foo,)>(Box::new(move
                        |input: &(&mut Foo,)|
                        {
                            if condition(&*input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for ret_mut_ref".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&mut Foo,),
                    &mut u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&mut Foo,)>(&object_mock_id,
                "ret_mut_ref", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

pub struct PredicateFooRet_owned(pub context::Predicate);

pub struct ReturnFooRet_owned(pub context::ReturnValDoublePointer);

impl ReturnFooRet_owned {
    pub fn from_fn(closure: impl Fn() -> PublicFoo + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    PublicFoo>(Box::new(move |()| closure())))
    }
}

impl PredicateFooRet_owned {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "ret_owned");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

impl Foo {
    pub fn on_call_ret_owned(condition: impl Fn() -> bool + 'static,
        ret: impl Fn() -> PublicFoo + 'static) {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "ret_owned");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()|
                        {
                            if condition() {
                                Ok(())
                            } else {
                                Err("on_call condition failed for ret_owned".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(),
                    PublicFoo>(Box::new(move |()| ret()));
        context::add_method_on_call::<()>(&object_mock_id, "ret_owned",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

pub struct PredicateFooStatic_method(pub context::Predicate);

pub struct ReturnFooStatic_method(pub context::ReturnValDoublePointer);

impl ReturnFooStatic_method {
    pub fn from_fn(closure: impl Fn() -> () + 'static) -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| closure())))
    }
}

impl PredicateFooStatic_method {
    pub fn from_fn(closure:
            impl Fn() -> context::errors::PredicateResult<()> + 'static)
        -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_Foo", "static_method");
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()| closure()));
        Self(context::Predicate::create_single::<()>(&mock_id, cond))
    }
}

impl Foo {
    pub fn on_call_static_method(condition: impl Fn() -> bool + 'static,
        ret: impl Fn() -> () + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_Foo", "static_method");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<()>(Box::new(move
                        |input: &()|
                        {
                            if condition() {
                                Ok(())
                            } else {
                                Err("on_call condition failed for static_method".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(),
                    ()>(Box::new(move |()| ret()));
        context::add_method_on_call::<()>(&object_mock_id, "static_method",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl Foo {
    pub fn on_call_fallback(condition: impl Fn(&Foo) -> bool + 'static,
        ret: impl Fn(&Foo) -> u32 + 'static) {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "fallback");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&Foo,)>(Box::new(move
                        |input: &(&Foo,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for fallback".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&Foo,),
                    u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&Foo,)>(&object_mock_id, "fallback",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl NoDefaultStruct {
    pub fn new(value: std::string::String) -> NoDefaultStruct {
        let mock_id =
            context::MockId::new_adt_static("fns_NoDefaultStruct", "new");
        let slf: Self =
            if context::contains_id(&mock_id) {
                let public: PublicNoDefaultStruct =
                    context::run_mock::<(std::string::String,),
                                PublicNoDefaultStruct>(mock_id, (value,)).unwrap();
                public.into()
            } else { Self { value } };
        let _ =
            context::register_mock(&context::MockId::new_adt_static("fns_NoDefaultStruct",
                        "get_value"));
        slf
    }
    pub fn get_value(&self) -> &str {
        let mock_id =
            context::MockId::new_adt_static("fns_NoDefaultStruct",
                "get_value");
        match context::run_mock::<(&NoDefaultStruct,), &str>(mock_id, (self,))
            {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `get_value`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

pub struct PublicNoDefaultStruct {
    pub value: std::string::String,
}

impl Into<NoDefaultStruct> for PublicNoDefaultStruct {
    fn into(self) -> NoDefaultStruct { NoDefaultStruct { value: self.value } }
}

pub struct PredicateNoDefaultStructNew(pub context::Predicate);

pub struct ReturnNoDefaultStructNew(pub context::ReturnValDoublePointer);

impl ReturnNoDefaultStructNew {
    pub fn from_fn(closure:
            impl Fn(std::string::String) -> PublicNoDefaultStruct + 'static)
        -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(std::string::String,),
                    PublicNoDefaultStruct>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateNoDefaultStructNew {
    pub fn from_fn(closure:
            impl Fn(&std::string::String)
            -> context::errors::PredicateResult<()> + 'static) -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_NoDefaultStruct", "new");
        let cond =
            context::ConditionDoublePointer::from_fn::<(std::string::String,)>(Box::new(move
                        |input: &(std::string::String,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(std::string::String,)>(&mock_id,
                cond))
    }
}

impl NoDefaultStruct {
    pub fn on_call_new(condition:
            impl Fn(&std::string::String) -> bool + 'static,
        ret:
            impl Fn(std::string::String) -> PublicNoDefaultStruct + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_NoDefaultStruct", "new");
        let object_mock_id =
            context::AdtId::new("fns_NoDefaultStruct",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(std::string::String,)>(Box::new(move
                        |input: &(std::string::String,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else { Err("on_call condition failed for new".into()) }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(std::string::String,),
                    PublicNoDefaultStruct>(Box::new(move |(_0,)| ret(_0)));
        context::add_method_on_call::<(std::string::String,)>(&object_mock_id,
                "new", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl NoDefaultStruct {
    pub fn on_call_get_value(condition:
            impl Fn(&NoDefaultStruct) -> bool + 'static,
        ret: impl Fn(&NoDefaultStruct) -> &str + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_NoDefaultStruct",
                "get_value");
        let object_mock_id =
            context::AdtId::new("fns_NoDefaultStruct",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&NoDefaultStruct,)>(Box::new(move
                        |input: &(&NoDefaultStruct,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for get_value".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&NoDefaultStruct,),
                    &str>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&NoDefaultStruct,)>(&object_mock_id,
                "get_value", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl std::fmt::Debug for ClosureWrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>)
        -> std::result::Result<(), std::fmt::Error> {
        let mock_id =
            context::MockId::new_adt_static("fns_ClosureWrapper", "fmt");
        match context::run_mock::<(&ClosureWrapper,
                    &mut std::fmt::Formatter<'_>),
                    std::result::Result<(),
                    std::fmt::Error>>(mock_id, (self, f)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `fmt`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

impl ClosureWrapper {
    pub fn on_call_fmt(condition:
            impl Fn(&ClosureWrapper, &&mut std::fmt::Formatter<'_>) -> bool +
            'static,
        ret:
            impl Fn(&ClosureWrapper, &mut std::fmt::Formatter<'_>)
            -> std::result::Result<(), std::fmt::Error> + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_ClosureWrapper", "fmt");
        let object_mock_id =
            context::AdtId::new("fns_ClosureWrapper",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&ClosureWrapper,
                    &mut std::fmt::Formatter<'_>)>(Box::new(move
                        |input: &(&ClosureWrapper, &mut std::fmt::Formatter<'_>)|
                        {
                            if condition(input.0, &input.1) {
                                Ok(())
                            } else { Err("on_call condition failed for fmt".into()) }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&ClosureWrapper,
                    &mut std::fmt::Formatter<'_>),
                    std::result::Result<(),
                    std::fmt::Error>>(Box::new(move |(_self, _0)|
                        ret(_self, _0)));
        context::add_method_on_call::<(&ClosureWrapper,
                    &mut std::fmt::Formatter<'_>)>(&object_mock_id, "fmt",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl InternalBehavior for Foo {}

impl Computable for Foo {
    fn compute(&self) -> u32 {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "compute");
        match context::run_mock::<(&Foo,), u32>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `compute`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

impl Foo {
    pub fn on_call_compute(condition: impl Fn(&Foo) -> bool + 'static,
        ret: impl Fn(&Foo) -> u32 + 'static) {
        let mock_id = context::MockId::new_adt_static("fns_Foo", "compute");
        let object_mock_id =
            context::AdtId::new("fns_Foo", context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&Foo,)>(Box::new(move
                        |input: &(&Foo,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for compute".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&Foo,),
                    u32>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&Foo,)>(&object_mock_id, "compute",
                &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl Describable {
    pub fn describe(&self) -> &'static str {
        let mock_id =
            context::MockId::new_adt_static("fns_Describable", "describe");
        match context::run_mock::<(&Describable,),
                    &'static str>(mock_id, (self,)) {
            Ok(res) => res,
            Err(e) =>
                match e {
                    context::MockError::Other(e) =>
                        panic!("unexpected Error: {:?}", e),
                    context::MockError::PredicateError(e) =>
                        panic!("{:?}", e.0),
                    context::MockError::NoMatchingId =>
                        panic!("mock_crate: no mock registered for `describe`"),
                    context::MockError::AlreadyRegistered => unreachable!(),
                },
        }
    }
}

impl Describable {
    pub fn on_call_describe(condition:
            impl Fn(&Describable) -> bool + 'static,
        ret: impl Fn(&Describable) -> &'static str + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_Describable", "describe");
        let object_mock_id =
            context::AdtId::new("fns_Describable",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(&Describable,)>(Box::new(move
                        |input: &(&Describable,)|
                        {
                            if condition(input.0) {
                                Ok(())
                            } else {
                                Err("on_call condition failed for describe".into())
                            }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(&Describable,),
                    &'static str>(Box::new(move |(_self,)| ret(_self)));
        context::add_method_on_call::<(&Describable,)>(&object_mock_id,
                "describe", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

impl Describable {
    pub fn new(label: std::string::String) -> Describable {
        let mock_id =
            context::MockId::new_adt_static("fns_Describable", "new");
        let slf: Self =
            if context::contains_id(&mock_id) {
                let public: PublicDescribable =
                    context::run_mock::<(std::string::String,),
                                PublicDescribable>(mock_id, (label,)).unwrap();
                public.into()
            } else { Self { label } };
        slf
    }
}

pub struct PublicDescribable {
    pub label: std::string::String,
}

impl Into<Describable> for PublicDescribable {
    fn into(self) -> Describable { Describable { label: self.label } }
}

pub struct PredicateDescribableNew(pub context::Predicate);

pub struct ReturnDescribableNew(pub context::ReturnValDoublePointer);

impl ReturnDescribableNew {
    pub fn from_fn(closure:
            impl Fn(std::string::String) -> PublicDescribable + 'static)
        -> Self {
        Self(context::ReturnValDoublePointer::from_fn::<(std::string::String,),
                    PublicDescribable>(Box::new(move |(_0,)| closure(_0))))
    }
}

impl PredicateDescribableNew {
    pub fn from_fn(closure:
            impl Fn(&std::string::String)
            -> context::errors::PredicateResult<()> + 'static) -> Self {
        let mock_id =
            context::MockId::new_adt_static("fns_Describable", "new");
        let cond =
            context::ConditionDoublePointer::from_fn::<(std::string::String,)>(Box::new(move
                        |input: &(std::string::String,)| closure(&input.0)));
        Self(context::Predicate::create_single::<(std::string::String,)>(&mock_id,
                cond))
    }
}

impl Describable {
    pub fn on_call_new(condition:
            impl Fn(&std::string::String) -> bool + 'static,
        ret: impl Fn(std::string::String) -> PublicDescribable + 'static) {
        let mock_id =
            context::MockId::new_adt_static("fns_Describable", "new");
        let object_mock_id =
            context::AdtId::new("fns_Describable",
                context::AdtIdNumber::default());
        let cond =
            context::ConditionDoublePointer::from_fn::<(std::string::String,)>(Box::new(move
                        |input: &(std::string::String,)|
                        {
                            if condition(&input.0) {
                                Ok(())
                            } else { Err("on_call condition failed for new".into()) }
                        }));
        let ret_ptr =
            context::ReturnValDoublePointer::from_fn::<(std::string::String,),
                    PublicDescribable>(Box::new(move |(_0,)| ret(_0)));
        context::add_method_on_call::<(std::string::String,)>(&object_mock_id,
                "new", &mock_id, cond, ret_ptr, None).unwrap();
    }
}

