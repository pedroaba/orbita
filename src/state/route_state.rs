use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum RouteEnum {
    #[default]
    Home,
    Settings,
}

thread_local! {
    static CURRENT_ROUTE: Cell<RouteEnum> =
        const { Cell::new(RouteEnum::Home) };
}

pub(crate) struct RouteState;

impl RouteState {
    pub(crate) fn current() -> RouteEnum {
        CURRENT_ROUTE.get()
    }

    pub(crate) fn navigate(theme: RouteEnum) {
        CURRENT_ROUTE.set(theme);
    }
}
