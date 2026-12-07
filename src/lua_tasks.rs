use mlua::{Function, Lua, ObjectLike, Table, Value};
use mlua::prelude::{LuaError, LuaResult};
use crate::lua_handler::LuaHandler;

enum AddTaskType {
    Default,
    Sealed,
    Override
}

fn lua_add_task_shared(lua: &Lua, params: Table, add_type: AddTaskType) -> LuaResult<Table> {
    let name = params.get::<String>("name")?;
    let help_text = params.get::<String>("help_text").unwrap_or(String::new());
    let depends = params.get::<Table>("depends").unwrap_or(lua.create_table()?);
    let action = params.get::<Function>("action")?;
    let sealed = match add_type {
        AddTaskType::Sealed => true,
        _ => params.get::<bool>("sealed").unwrap_or(false)
    };

    let tasks = lua.globals().get::<Table>("__tasks")?;
    let mut base = Value::Nil;
    if tasks.contains_key(name.as_str())? {
        base = tasks.get(name.as_str())?;
        if base.is_table() && base.as_table().unwrap().get::<bool>("sealed").unwrap_or(false) {
            return Err(LuaError::RuntimeError(format!("Cannot override task '{}': Task is marked sealed!", name)))
        }

        match add_type {
            AddTaskType::Override => { },
            _ => {
                return Err(LuaError::RuntimeError(format!("Task '{}' is already defined!", name)));
            }
        };
    }

    let task = lua.create_table()?;
    task.set("name", name.clone())?;
    task.set("help_text", help_text)?;
    task.set("depends", depends)?;
    task.set("action", action)?;
    task.set("sealed", sealed)?;
    task.set("base", base)?;
    tasks.set(name.clone(), task)?;
    Ok(tasks.get(name)?)
}

fn lua_add_task(lua: &Lua, params: Table) -> LuaResult<Table> {
    lua_add_task_shared(lua, params, AddTaskType::Default)
}
fn lua_add_task_sealed(lua: &Lua, params: Table) -> LuaResult<Table> {
    lua_add_task_shared(lua, params, AddTaskType::Sealed)
}
fn lua_add_task_override(lua: &Lua, params: Table) -> LuaResult<Table> {
    lua_add_task_shared(lua, params, AddTaskType::Override)
}
fn lua_get_task(lua: &Lua, name: String) -> LuaResult<Value> {
    let tasks = lua.globals().get::<Table>("__tasks")?;
    match tasks.get::<Table>(name.as_str()) {
        Ok(task) => Ok(Value::Table(task)),
        Err(_) => Ok(Value::Nil)
    }
}

fn lua_run_task_internal(lua: &Lua, task: Table, task_args: Vec<String>) -> LuaResult<()> {
    if let Ok(depends) = task.get::<Table>("depends") {
        for dep in depends.pairs::<i32, String>() {
            let task_name = dep.unwrap().1;
            let tasks = lua.globals().get::<Table>("__tasks")?;
            lua_run_task_internal(lua, tasks.get::<Table>(task_name.as_str())?, task_args.clone())?;
        }
    }
    let action = task.get::<Function>("action")?;
    action.call::<()>((task, task_args))
}

fn lua_run_task(lua: &Lua, args: (String, Vec<String>)) -> LuaResult<()> {
    let name = args.0;
    let task_args = args.1;
    let tasks = lua.globals().get::<Table>("__tasks")?;
    match tasks.get::<Table>(name.as_str()) {
        Ok(task) => {
            lua_run_task_internal(lua, task, task_args)
        },
        Err(_) => Err(LuaError::RuntimeError(format!("Task '{}' not found", name)))
    }
}
fn lua_get_all_tasks(lua: &Lua, _:()) -> LuaResult<Table> {
    lua.globals().get::<Table>("__tasks")
}

pub fn execute_task(lua: &mut LuaHandler, name: String, args: Vec<String>) -> LuaResult<()> {
    let state = lua.state().clone();
    state.globals().get::<Function>("run_tasks")?.call((name, args))
}

pub fn lua_tasks_register(lua: &Lua) -> LuaResult<()> {
    lua.globals().set("__tasks", lua.create_table()?)?;
    lua.globals().set("add_task", lua.create_function(lua_add_task)?)?;
    lua.globals().set("add_task_sealed", lua.create_function(lua_add_task_sealed)?)?;
    lua.globals().set("add_task_override", lua.create_function(lua_add_task_override)?)?;
    lua.globals().set("get_task", lua.create_function(lua_get_task)?)?;
    lua.globals().set("run_task", lua.create_function(lua_run_task)?)?;
    lua.globals().set("get_all_tasks", lua.create_function(lua_get_all_tasks)?)?;

    Ok(())
}

mod tests {
    use mlua::{Function, Table};
    use crate::lua_handler::LuaHandler;

    #[test]
    fn test_lua_tasks() {
        let lua = LuaHandler::new().unwrap();
        let state = lua.state();

        let task = state.load("return add_task { name = 'test', help_text = 'Test example', depends = { 'run_before' }, action = function(self, args) TEST = 'Hello' end }").eval::<Table>();
        assert!(task.is_ok(), "{:?}", task);
        let task = task.unwrap();
        assert_eq!(task.get::<String>("name").unwrap(), "test");
        assert_eq!(task.get::<String>("help_text").unwrap(), "Test example");
        assert!(task.get::<Table>("depends").is_ok());
        assert!(task.get::<Table>("depends").unwrap().get::<String>(1).is_ok());
        assert_eq!(task.get::<Table>("depends").unwrap().get::<String>(1).unwrap(), "run_before");
        assert!(task.get::<Function>("action").is_ok());
        task.get::<Function>("action").unwrap().call::<()>((task, state.create_table().unwrap())).unwrap();
        assert!(state.globals().get::<String>("TEST").is_ok());
        assert_eq!(state.globals().get::<String>("TEST").unwrap(), "Hello");

        state.globals().set("__tasks", state.create_table().unwrap()).unwrap();

        let task = state.load(
            r#"
            add_task {
                name = "test",
                help_text = "Test example",
                action = function(self, args)
                    TEST = "Hello"
                end
            }
            return add_task {
                name = "test",
                help_text = "Overridden task",
                depends = { 'run_before' },
                action = function(self, args)
                    TEST = "Bye!"
                end
            }
            "#
        ).eval::<Table>();
        assert!(task.is_err());

        state.globals().set("__tasks", state.create_table().unwrap()).unwrap();

        let task = state.load(
            r#"
            add_task_sealed {
                name = "test",
                help_text = "Test example",
                action = function(self, args)
                    TEST = "Hello"
                end
            }
            return add_task_override {
                name = "test",
                help_text = "Overridden task",
                depends = { 'run_before' },
                action = function(self, args)
                    TEST = "Bye!"
                end
            }
            "#
        ).eval::<Table>();
        assert!(task.is_err());

        state.globals().set("__tasks", state.create_table().unwrap()).unwrap();

        let task = state.load(
            r#"
            add_task {
                name = "test",
                help_text = "Test example",
                sealed = true,
                action = function(self, args)
                    TEST = "Hello"
                end
            }
            return add_task_override {
                name = "test",
                help_text = "Overridden task",
                depends = { 'run_before' },
                action = function(self, args)
                    TEST = "Bye!"
                end
            }
            "#
        ).eval::<Table>();
        assert!(task.is_err());

        state.globals().set("__tasks", state.create_table().unwrap()).unwrap();

        let task = state.load(
            r#"
            add_task {
                name = "test",
                help_text = "Test example",
                action = function(self, args)
                    TEST = "Hello"
                end
            }
            return add_task_override {
                name = "test",
                help_text = "Overridden task",
                depends = { 'run_before' },
                action = function(self, args)
                    TEST = "Bye!"
                end
            }
            "#
        ).eval::<Table>();
        assert!(task.is_ok(), "{:?}", task);
        let task = task.unwrap();
        assert_eq!(task.get::<String>("name").unwrap(), "test");
        assert_eq!(task.get::<String>("help_text").unwrap(), "Overridden task");
        assert!(task.get::<Table>("depends").is_ok());
        assert!(task.get::<Table>("depends").unwrap().get::<String>(1).is_ok());
        assert_eq!(task.get::<Table>("depends").unwrap().get::<String>(1).unwrap(), "run_before");
        assert!(task.get::<Function>("action").is_ok());
        task.get::<Function>("action").unwrap().call::<()>((task, state.create_table().unwrap())).unwrap();
        assert!(state.globals().get::<String>("TEST").is_ok());
        assert_eq!(state.globals().get::<String>("TEST").unwrap(), "Bye!");

        let result = state.load(r"assert(assert(get_task('test'), 'Task \'test\' is not defined!').help_text == 'Overridden task')").exec();
        assert!(result.is_ok(), "{:?}", result);
    }
}