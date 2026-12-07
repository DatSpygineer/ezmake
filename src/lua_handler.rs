use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::rc::Rc;
use mlua::{FromLuaMulti, Lua, ObjectLike, StdLib, Table, Value};
use mlua::chunk::Chunk;
use mlua::prelude::{LuaError, LuaResult, LuaValue};
use crate::lua_os_module::lua_os_register;
use crate::lua_paths_module::lua_paths_register;
use crate::lua_tasks::lua_tasks_register;

fn lua_load_with_env<T : FromLuaMulti>(lua: &Lua, script_path: &PathBuf) -> LuaResult<T> {
    let env = lua.create_table()?;
    let meta = lua.create_table()?;
    meta.set("__index", lua.globals())?;
    env.set_metatable(Some(meta))?;

    env.set("current_script_path", script_path.to_str().unwrap())?;

    let mut script = String::new();
    let mut file = File::open(script_path)?;
    file.read_to_string(&mut script)?;
    let mut chunk = lua.load(script);
    chunk = chunk.set_environment(env);
    chunk.eval::<T>()
}



pub struct LuaHandler {
    state: Rc<Lua>
}
impl LuaHandler {
    pub fn new() -> LuaResult<LuaHandler> {
        let state = Lua::new();
        state.load_std_libs(StdLib::TABLE | StdLib::STRING | StdLib::UTF8 | StdLib::MATH | StdLib::COROUTINE)?;
        lua_paths_register(&state)?;
        lua_os_register(&state)?;
        lua_tasks_register(&state)?;

        state.globals().set("argparse", state.load(include_str!("../thirdparty/argparse.lua")).eval::<Table>()?)?;

        state.globals().set("import", state.create_function(|lua, module: String| -> LuaResult<Value> {
            let search_paths: Vec<PathBuf> = lua.globals().get::<Vec<String>>("__module_paths_search_paths").unwrap_or(Vec::new()).iter().map(|x| PathBuf::from(x)).collect();
            if module.ends_with(".lua") {
                let path = PathBuf::from(module.clone());
                if path.is_absolute() {
                    return match lua_load_with_env::<Value>(&lua, &path) {
                        Ok(result) => Ok(result),
                        Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                    };
                } else {
                    for search_path in search_paths {
                        let full_path = search_path.canonicalize()?.join(&path);
                        return match lua_load_with_env::<Value>(&lua, &full_path) {
                            Ok(result) => Ok(result),
                            Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                        };
                    }

                    let full_path = path.canonicalize()?;
                    return match lua_load_with_env::<Value>(&lua, &full_path) {
                        Ok(result) => Ok(result),
                        Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                    };
                }
            } else {
                let path = PathBuf::from(module.clone()).join(PathBuf::from("init.lua"));
                if path.is_absolute() {
                    return match lua_load_with_env::<Value>(&lua, &path) {
                        Ok(result) => Ok(result),
                        Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                    };
                } else {
                    for search_path in search_paths {
                        let full_path = search_path.canonicalize()?.join(&path);
                        return match lua_load_with_env::<Value>(&lua, &full_path) {
                            Ok(result) => Ok(result),
                            Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                        };
                    }

                    let full_path = path.canonicalize()?;
                    return match lua_load_with_env::<Value>(&lua, &full_path) {
                        Ok(result) => Ok(result),
                        Err(e) => Err(LuaError::RuntimeError(format!("Failed to load module '{}': {}", module, e)))
                    };
                }
            }
        })?)?;

        state.globals().set("shell", state.create_function(|lua, cmd: Vec<String>| -> LuaResult<i32> {
            match std::process::Command::new(cmd[0].clone()).args(&cmd[1..]).spawn()?.wait() {
                Ok(exit_status) => Ok(exit_status.code().unwrap_or(-1)),
                Err(e) => Err(LuaError::RuntimeError(format!("Failed to spawn process: {}", e)))
            }
        })?)?;

        Ok(LuaHandler { state: Rc::new(state) })
    }
    pub fn state(&self) -> Rc<Lua> {
        self.state.clone()
    }

    pub fn load<T : FromLuaMulti>(&mut self, script_path: &PathBuf) -> LuaResult<T> {
        lua_load_with_env::<T>(&self.state, script_path)
    }
}

mod tests {
    use mlua::Table;
    use crate::lua_handler::LuaHandler;

    #[test]
    fn test_argparse() {
        let lua = LuaHandler::new().unwrap();
        let state = lua.state();

        let args = state.load(
            r#"
            local parser = argparse('test', 'This is an argparse test')
            parser:argument('positional', 'Positional argument')
            parser:option('-t --test', 'Test option')
            return parser:parse { '1', '--test', '2' }
            "#
        ).eval::<Table>();

        assert!(args.is_ok(), "{:?}", args.err());
        let args_unwrapped = args.unwrap();
        let result = args_unwrapped.get::<String>("positional".to_string());
        assert!(result.is_ok(), "{:?}", result.err());
        assert_eq!(result.unwrap().clone(), "1".to_string());
        let result = args_unwrapped.get::<String>("test".to_string());
        assert!(result.is_ok(), "{:?}", result);
        assert_eq!(result.unwrap().clone(), "2".to_string());
    }
}