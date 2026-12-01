//! Settings that are either a plain value or a closure evaluated when needed.
//!
//! Filament PHP lets nearly every setter take a value or a closure, and injects utilities into
//! the closure by parameter name (`$get`, `$state`, `$record`). Here a closure names the
//! utilities it wants by type instead, and may be sync or async:
//!
//! ```ignore
//! TextInput::make("nickname")
//!     .label("Nickname")
//!     .visible(|get: Get| get.filled("name"))
//!     .required_when(async |record: Record<User>| record.is_admin().await)
//! ```

use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use laravel::{Result, abort_with};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The utilities available to closures at one point of an evaluation, looked up by type.
#[derive(Default)]
pub struct Scope {
    utilities: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Scope {
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes a utility available, replacing one of the same type.
    #[must_use]
    pub fn with<T: Send + Sync + 'static>(mut self, utility: T) -> Self {
        self.utilities.insert(TypeId::of::<T>(), Box::new(utility));
        self
    }

    pub fn get<T: 'static>(&self) -> Option<&T> {
        self.utilities.get(&TypeId::of::<T>()).and_then(|utility| utility.downcast_ref())
    }

    /// The utility of type `T`, or the error a closure asking for it should fail with.
    pub fn expect<T: 'static>(&self) -> Result<&T> {
        self.get().ok_or_else(|| abort_with(500, format!("`{}` can't be injected here.", type_name::<T>())))
    }
}

/// A utility a closure can take as an argument.
pub trait FromScope: Sized + Send {
    fn from_scope(scope: &Scope) -> Result<Self>;
}

type SyncFn<T> = dyn Fn(&Scope) -> Result<T> + Send + Sync;
type AsyncFn<T> = dyn for<'a> Fn(&'a Scope) -> BoxFuture<'a, Result<T>> + Send + Sync;

/// A value, or a closure that produces one.
pub enum Eval<T> {
    Value(T),
    Sync(Arc<SyncFn<T>>),
    Async(Arc<AsyncFn<T>>),
}

impl<T: Clone + Send + Sync> Eval<T> {
    /// The value, running the closure with utilities from `scope` if there is one.
    pub async fn evaluate(&self, scope: &Scope) -> Result<T> {
        match self {
            Self::Value(value) => Ok(value.clone()),
            Self::Sync(closure) => closure(scope),
            Self::Async(closure) => closure(scope).await,
        }
    }
}

impl<T: Clone> Clone for Eval<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Value(value) => Self::Value(value.clone()),
            Self::Sync(closure) => Self::Sync(Arc::clone(closure)),
            Self::Async(closure) => Self::Async(Arc::clone(closure)),
        }
    }
}

/// Anything a setter accepts for a setting of type `T`: a `T`, or a sync or async closure
/// returning `T` or `laravel::Result<T>` whose arguments implement [`FromScope`].
///
/// `Marker` only tells the implementations apart so the compiler can pick one; callers never
/// name it.
#[diagnostic::on_unimplemented(
    message = "expected `{T}`, or a closure returning `{T}` whose arguments can each be injected",
    note = "closure arguments need type annotations, such as `|get: Get| ...`"
)]
pub trait IntoEval<T, Marker> {
    fn into_eval(self) -> Eval<T>;
}

pub mod marker {
    use super::PhantomData;

    pub struct Value;
    pub struct Text;
    pub struct Sync<Args>(PhantomData<Args>);
    pub struct Async<Args>(PhantomData<Args>);
    pub struct TrySync<Args>(PhantomData<Args>);
    pub struct TryAsync<Args>(PhantomData<Args>);
}

impl<T> IntoEval<T, marker::Value> for T {
    fn into_eval(self) -> Eval<T> {
        Eval::Value(self)
    }
}

impl IntoEval<String, marker::Text> for &str {
    fn into_eval(self) -> Eval<String> {
        Eval::Value(self.to_owned())
    }
}

macro_rules! closures {
    ($($argument:ident),*) => {
        impl<T, F, $($argument),*> IntoEval<T, marker::Sync<($($argument,)*)>> for F
        where
            F: Fn($($argument),*) -> T + Send + Sync + 'static,
            $($argument: FromScope,)*
        {
            #[allow(unused_variables)]
            fn into_eval(self) -> Eval<T> {
                Eval::Sync(Arc::new(move |scope| Ok(self($($argument::from_scope(scope)?),*))))
            }
        }

        impl<T, F, Fut, $($argument),*> IntoEval<T, marker::Async<($($argument,)*)>> for F
        where
            F: Fn($($argument),*) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = T> + Send + 'static,
            T: 'static,
            $($argument: FromScope,)*
        {
            #[allow(unused_variables, non_snake_case)]
            fn into_eval(self) -> Eval<T> {
                Eval::Async(Arc::new(move |scope| {
                    let arguments: Result<($($argument,)*)> = (|| Ok(($($argument::from_scope(scope)?,)*)))();
                    match arguments {
                        Ok(($($argument,)*)) => {
                            let future = self($($argument),*);
                            Box::pin(async move { Ok(future.await) })
                        }
                        Err(error) => Box::pin(async move { Err(error) }),
                    }
                }))
            }
        }

        impl<T, F, $($argument),*> IntoEval<T, marker::TrySync<($($argument,)*)>> for F
        where
            F: Fn($($argument),*) -> Result<T> + Send + Sync + 'static,
            $($argument: FromScope,)*
        {
            #[allow(unused_variables)]
            fn into_eval(self) -> Eval<T> {
                Eval::Sync(Arc::new(move |scope| self($($argument::from_scope(scope)?),*)))
            }
        }

        impl<T, F, Fut, $($argument),*> IntoEval<T, marker::TryAsync<($($argument,)*)>> for F
        where
            F: Fn($($argument),*) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = Result<T>> + Send + 'static,
            T: 'static,
            $($argument: FromScope,)*
        {
            #[allow(unused_variables, non_snake_case)]
            fn into_eval(self) -> Eval<T> {
                Eval::Async(Arc::new(move |scope| {
                    let arguments: Result<($($argument,)*)> = (|| Ok(($($argument::from_scope(scope)?,)*)))();
                    match arguments {
                        Ok(($($argument,)*)) => Box::pin(self($($argument),*)),
                        Err(error) => Box::pin(async move { Err(error) }),
                    }
                }))
            }
        }
    };
}

closures!();
closures!(A1);
closures!(A1, A2);
closures!(A1, A2, A3);
closures!(A1, A2, A3, A4);
closures!(A1, A2, A3, A4, A5);
closures!(A1, A2, A3, A4, A5, A6);

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct Name(String);

    impl FromScope for Name {
        fn from_scope(scope: &Scope) -> Result<Self> {
            scope.expect::<Self>().cloned()
        }
    }

    #[derive(Clone)]
    struct Count(u32);

    impl FromScope for Count {
        fn from_scope(scope: &Scope) -> Result<Self> {
            scope.expect::<Self>().cloned()
        }
    }

    /// Setters as components declare them, to check what callers can pass without annotations.
    #[derive(Default)]
    struct Field {
        label: Option<Eval<String>>,
        max_length: Option<Eval<u32>>,
        required: Option<Eval<bool>>,
        placeholder: Option<Eval<Option<String>>>,
    }

    impl Field {
        fn label<M>(mut self, label: impl IntoEval<String, M>) -> Self {
            self.label = Some(label.into_eval());
            self
        }

        fn max_length<M>(mut self, length: impl IntoEval<u32, M>) -> Self {
            self.max_length = Some(length.into_eval());
            self
        }

        fn required_when<M>(mut self, condition: impl IntoEval<bool, M>) -> Self {
            self.required = Some(condition.into_eval());
            self
        }

        fn placeholder<M>(mut self, placeholder: impl IntoEval<Option<String>, M>) -> Self {
            self.placeholder = Some(placeholder.into_eval());
            self
        }
    }

    fn scope() -> Scope {
        Scope::new().with(Name("Michi".into())).with(Count(3))
    }

    #[tokio::test]
    async fn setters_take_values_without_annotations() {
        let field = Field::default()
            .label("Title")
            .max_length(255)
            .required_when(true)
            .placeholder(None);

        assert_eq!(field.label.unwrap().evaluate(&scope()).await.unwrap(), "Title");
        assert_eq!(field.max_length.unwrap().evaluate(&scope()).await.unwrap(), 255);
        assert!(field.required.unwrap().evaluate(&scope()).await.unwrap());
        assert_eq!(field.placeholder.unwrap().evaluate(&scope()).await.unwrap(), None);

        let label = Field::default().label(String::from("Owned")).label.unwrap();
        assert_eq!(label.evaluate(&scope()).await.unwrap(), "Owned");
    }

    #[tokio::test]
    async fn sync_closures_get_the_utilities_they_name() {
        let field = Field::default()
            .label(|name: Name| format!("Hello {}", name.0))
            .max_length(|count: Count, name: Name| count.0 + name.0.len() as u32)
            .required_when(|| true);

        assert_eq!(field.label.unwrap().evaluate(&scope()).await.unwrap(), "Hello Michi");
        assert_eq!(field.max_length.unwrap().evaluate(&scope()).await.unwrap(), 8);
        assert!(field.required.unwrap().evaluate(&scope()).await.unwrap());
    }

    #[tokio::test]
    async fn async_closures_are_awaited() {
        let field = Field::default()
            .label(async |name: Name| {
                tokio::task::yield_now().await;
                name.0.to_uppercase()
            })
            .required_when(|count: Count| async move { count.0 > 2 })
            .max_length(async || 10);

        assert_eq!(field.label.unwrap().evaluate(&scope()).await.unwrap(), "MICHI");
        assert!(field.required.unwrap().evaluate(&scope()).await.unwrap());
        assert_eq!(field.max_length.unwrap().evaluate(&scope()).await.unwrap(), 10);
    }

    #[tokio::test]
    async fn closures_may_fail() {
        let field = Field::default()
            .label(|name: Name| -> Result<String> { Ok(name.0) })
            .required_when(async |count: Count| -> Result<bool> {
                let parsed: u32 = "3".parse().map_err(|_| abort_with(500, "not a number"))?;
                Ok(count.0 == parsed)
            })
            .max_length(async || -> Result<u32> { Err(abort_with(500, "the database is down")) });

        assert_eq!(field.label.unwrap().evaluate(&scope()).await.unwrap(), "Michi");
        assert!(field.required.unwrap().evaluate(&scope()).await.unwrap());
        assert!(field.max_length.unwrap().evaluate(&scope()).await.is_err());
    }

    #[tokio::test]
    async fn a_missing_utility_is_an_error_not_a_panic() {
        let label = Field::default().label(|name: Name| name.0).label.unwrap();
        let later = Field::default().label(async |name: Name| name.0).label.unwrap();

        assert!(label.evaluate(&Scope::new()).await.is_err());
        assert!(later.evaluate(&Scope::new()).await.is_err());
    }
}
