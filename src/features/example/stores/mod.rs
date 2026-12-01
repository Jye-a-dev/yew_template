use std::rc::Rc;

use yew::prelude::*;

use crate::features::example::api::{load_tasks, save_tasks};
use crate::features::example::schemas::CreateTaskSchema;
use crate::features::example::types::{TaskFilter, TaskItem, TaskStats};

#[derive(Clone, PartialEq)]
pub struct ExampleStore {
    pub tasks: Rc<Vec<TaskItem>>,
    pub visible_tasks: Rc<Vec<TaskItem>>,
    pub stats: TaskStats,
    pub filter: TaskFilter,
    pub search_query: String,
    pub on_add: Callback<CreateTaskSchema>,
    pub on_toggle: Callback<u64>,
    pub on_delete: Callback<u64>,
    pub on_set_filter: Callback<TaskFilter>,
    pub on_set_search: Callback<String>,
}

#[derive(Properties, PartialEq)]
pub struct ExampleProviderProps {
    #[prop_or_default]
    pub children: Html,
}

#[function_component(ExampleProvider)]
pub fn example_provider(props: &ExampleProviderProps) -> Html {
    let tasks = use_state(load_tasks);
    let filter = use_state(|| TaskFilter::All);
    let search_query = use_state(String::new);

    // Sync tasks to localStorage whenever tasks state updates.
    {
        let tasks_snapshot = (*tasks).clone();
        use_effect_with(tasks_snapshot, |current_tasks| {
            save_tasks(current_tasks);
            || ()
        });
    }

    // Memoize filtered list based on tasks, filter, and search query.
    let visible_tasks = use_memo(
        ((*tasks).clone(), *filter, (*search_query).clone()),
        |(all_tasks, active_filter, query)| {
            let needle = query.trim().to_lowercase();
            all_tasks
                .iter()
                .filter(|item| match active_filter {
                    TaskFilter::All => true,
                    TaskFilter::Active => !item.completed,
                    TaskFilter::Completed => item.completed,
                })
                .filter(|item| {
                    needle.is_empty()
                        || item.title.to_lowercase().contains(&needle)
                        || item.notes.to_lowercase().contains(&needle)
                })
                .cloned()
                .collect::<Vec<_>>()
        },
    );

    // Memoize task statistics.
    let stats = use_memo((*tasks).clone(), |all_tasks| {
        let total = all_tasks.len();
        let completed = all_tasks.iter().filter(|item| item.completed).count();
        TaskStats {
            total,
            completed,
            active: total.saturating_sub(completed),
        }
    });

    let on_add = {
        let tasks = tasks.clone();
        Callback::from(move |payload: CreateTaskSchema| {
            let mut next = (*tasks).clone();
            let next_id = next.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            next.insert(
                0,
                TaskItem {
                    id: next_id,
                    title: payload.title.trim().to_owned(),
                    notes: payload.notes.trim().to_owned(),
                    priority: payload.priority,
                    completed: false,
                },
            );
            tasks.set(next);
        })
    };

    let on_toggle = {
        let tasks = tasks.clone();
        Callback::from(move |id: u64| {
            let next = (*tasks)
                .iter()
                .cloned()
                .map(|mut item| {
                    if item.id == id {
                        item.completed = !item.completed;
                    }
                    item
                })
                .collect::<Vec<_>>();
            tasks.set(next);
        })
    };

    let on_delete = {
        let tasks = tasks.clone();
        Callback::from(move |id: u64| {
            let next = (*tasks)
                .iter()
                .filter(|item| item.id != id)
                .cloned()
                .collect::<Vec<_>>();
            tasks.set(next);
        })
    };

    let on_set_filter = {
        let filter = filter.clone();
        Callback::from(move |next_filter: TaskFilter| {
            filter.set(next_filter);
        })
    };

    let on_set_search = {
        let search_query = search_query.clone();
        Callback::from(move |next_query: String| {
            search_query.set(next_query);
        })
    };

    let store = ExampleStore {
        tasks: Rc::new((*tasks).clone()),
        visible_tasks,
        stats: *stats,
        filter: *filter,
        search_query: (*search_query).clone(),
        on_add,
        on_toggle,
        on_delete,
        on_set_filter,
        on_set_search,
    };

    html! {
        <ContextProvider<ExampleStore> context={store}>
            { props.children.clone() }
        </ContextProvider<ExampleStore>>
    }
}

#[hook]
pub fn use_example_store() -> ExampleStore {
    use_context::<ExampleStore>()
        .expect("ExampleStore context not found. Wrap your app in <ExampleProvider>.")
}
