use std::path::PathBuf;
use mlua::Lua;
use mlua::prelude::LuaResult;

fn lua_paths_join(_: &Lua, strings: Vec<String>) -> LuaResult<String> {
    let mut pathbuf = PathBuf::new();
    for string in strings {
        pathbuf.push(string);
    }
    Ok(pathbuf.into_string().unwrap())
}

fn lua_paths_filename(_: &Lua, path: String) -> LuaResult<String> {
    let path_buf = PathBuf::from(path);
    match path_buf.file_name() {
        Some(filename) => Ok(String::from(filename.to_str().unwrap())),
        None => Ok(String::from(""))
    }
}
fn lua_paths_stem(_: &Lua, path: String) -> LuaResult<String> {
    let path_buf = PathBuf::from(path);
    match path_buf.file_stem() {
        Some(stem) => Ok(String::from(stem.to_str().unwrap())),
        None => Ok(String::from(""))
    }
}
fn lua_paths_extension(_: &Lua, path: String) -> LuaResult<String> {
    let path_buf = PathBuf::from(path);
    match path_buf.extension() {
        Some(filename) => Ok(format!(".{}", filename.to_str().unwrap())),
        None => Ok(String::from(""))
    }
}
fn lua_paths_parent(_: &Lua, path: String) -> LuaResult<String> {
    let path_buf = PathBuf::from(path);
    match path_buf.parent() {
        Some(parent) => Ok(String::from(parent.to_str().unwrap())),
        None => Ok(String::from(""))
    }
}
fn lua_paths_with_filename(_: &Lua, args: (String, String)) -> LuaResult<String> {
    let mut path_buf = PathBuf::from(args.0);
    let ext = path_buf.extension();
    path_buf = path_buf.with_file_name(args.1).with_extension(ext.unwrap());
    Ok(path_buf.into_string().unwrap())
}
fn lua_paths_with_extension(_: &Lua, args: (String, String)) -> LuaResult<String> {
    let mut path_buf = PathBuf::from(args.0);
    path_buf = path_buf.with_extension(args.1);
    Ok(path_buf.into_string().unwrap())
}
fn lua_paths_absolute(_: &Lua, path: String) -> LuaResult<String> {
    let path_buf = PathBuf::from(path);
    Ok(std::path::absolute(path_buf)?.into_string().unwrap())
}
fn lua_paths_relative(_: &Lua, args: (String, String)) -> LuaResult<String> {
    let path_buf = PathBuf::from(args.0);
    match path_buf.strip_prefix(args.1) {
        Ok(stripped) => Ok(String::from(stripped.to_str().unwrap())),
        Err(_) => Ok(path_buf.into_string().unwrap())
    }
}
fn lua_paths_exists(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.exists())
}
fn lua_paths_is_file(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.is_file())
}
fn lua_paths_is_dir(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.is_dir())
}
fn lua_paths_is_relative(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.is_relative())
}
fn lua_paths_is_absolute(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.is_absolute())
}
fn lua_paths_has_filename(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.file_name().is_some())
}
fn lua_paths_has_extension(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    Ok(path_buf.extension().is_some())
}
fn lua_paths_split(_: &Lua, path: String) -> LuaResult<(String, String)> {
    let path_buf = PathBuf::from(path);
    let filename = path_buf.file_name().unwrap().to_str().unwrap();
    match path_buf.parent() {
        Some(parent) => {
            Ok((String::from(parent.to_str().unwrap()), String::from(filename)))
        },
        None => Ok((String::from(""), path_buf.into_string().unwrap()))
    }
}
fn lua_paths_splitext(_: &Lua, path: String) -> LuaResult<(String, String)> {
    let path_buf = PathBuf::from(path);
    let extension = path_buf.extension().unwrap().to_str().unwrap();
    match path_buf.parent() {
        Some(parent) => {
            match path_buf.file_stem() {
                Some(stem) => {
                    let mut path = PathBuf::from(parent);
                    path.push(stem);
                    Ok((String::from(path.into_string().unwrap()), format!(".{}", extension)))
                },
                None => Ok((String::from(""), path_buf.into_string().unwrap()))
            }
        },
        None => {
            match path_buf.file_stem() {
                Some(stem) => {
                    Ok((String::from(stem.to_str().unwrap()), String::from(extension)))
                },
                None => Ok((String::from(""), path_buf.into_string().unwrap()))
            }
        }
    }
}

pub fn lua_paths_register(state: &Lua) -> LuaResult<()> {
    let paths_module = state.create_table()?;
    paths_module.set("join", state.create_function(lua_paths_join)?)?;
    paths_module.set("filename", state.create_function(lua_paths_filename)?)?;
    paths_module.set("stem", state.create_function(lua_paths_stem)?)?;
    paths_module.set("extension", state.create_function(lua_paths_extension)?)?;
    paths_module.set("parent", state.create_function(lua_paths_parent)?)?;
    paths_module.set("with_filename", state.create_function(lua_paths_with_filename)?)?;
    paths_module.set("with_extension", state.create_function(lua_paths_with_extension)?)?;
    paths_module.set("absolute", state.create_function(lua_paths_absolute)?)?;
    paths_module.set("relative", state.create_function(lua_paths_relative)?)?;

    paths_module.set("exists", state.create_function(lua_paths_exists)?)?;
    paths_module.set("is_file", state.create_function(lua_paths_is_file)?)?;
    paths_module.set("is_dir", state.create_function(lua_paths_is_dir)?)?;
    paths_module.set("is_relative", state.create_function(lua_paths_is_relative)?)?;
    paths_module.set("is_absolute", state.create_function(lua_paths_is_absolute)?)?;
    paths_module.set("has_filename", state.create_function(lua_paths_has_filename)?)?;
    paths_module.set("has_extension", state.create_function(lua_paths_has_extension)?)?;

    paths_module.set("split", state.create_function(lua_paths_split)?)?;
    paths_module.set("splitext", state.create_function(lua_paths_splitext)?)?;

    state.globals().set("path", paths_module)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Write;
    use std::path::PathBuf;
    use crate::lua_handler::LuaHandler;

    #[test]
    fn test_lua_paths_module() {
        let lua = LuaHandler::new().unwrap();
        let state = lua.state();
        
        // -- Join --
        
        let result = state.load("return path.join { 'a', 'b', 'c' }").eval::<String>();
        assert!(result.is_ok());
        let mut join_result_sample_path_buf = PathBuf::new();
        join_result_sample_path_buf.push("a");
        join_result_sample_path_buf.push("b");
        join_result_sample_path_buf.push("c");
        assert_eq!(result.unwrap(), join_result_sample_path_buf.into_string().unwrap());
        
        // -- Getters --

        let result = state.load("return path.filename('a/b/c.txt')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::from("c.txt"));

        let result = state.load("return path.extension('a/b/c.txt')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::from(".txt"));

        let result = state.load("return path.stem('a/b/c.txt')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), PathBuf::from("c"));

        let result = state.load("return path.parent('a/b/c.txt')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::from("a/b"));

        let result = state.load("return path.with_filename('a/b/c.txt', 'd')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::from("a/b/d.txt"));

        let result = state.load("return path.with_extension('a/b/c.txt', 'png')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::from("a/b/c.png"));

        let result = state.load("return path.absolute('a/b')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), std::path::absolute(PathBuf::from("a/b")).unwrap().into_string().unwrap());

        let result = state.load(format!("return path.relative('{0}/a/b', '{0}')", std::env::current_dir().unwrap().to_str().unwrap().replace("\\", "/"))).eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), PathBuf::from("a/b"));

        let result = state.load("return path.exists('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(!result.unwrap());

        // -- Checkers --

        let mut test_txt = File::create_new("test.txt").unwrap();
        test_txt.write_all(b"Hello world!").unwrap();
        test_txt.flush().unwrap();

        let result = state.load("return path.exists('test.txt')").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        let result = state.load("return path.is_file('test.txt')").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        let result = state.load("return path.is_file('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(!result.unwrap());

        std::fs::remove_file("test.txt").unwrap();
        std::fs::create_dir("test").unwrap();

        let result = state.load("return path.exists('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        let result = state.load("return path.is_dir('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        let result = state.load("return path.is_dir('test.txt')").eval::<bool>();
        assert!(result.is_ok());
        assert!(!result.unwrap());
        
        std::fs::remove_dir_all("test").unwrap();
        
        let result = state.load("return path.is_relative('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());
        
        let result = state.load(format!("return path.is_relative('{}')", std::env::current_dir().unwrap().to_str().unwrap().replace("\\", "/"))).eval::<bool>();
        assert!(result.is_ok());
        assert!(!result.unwrap());

        let result = state.load("return path.is_absolute('test')").eval::<bool>();
        assert!(result.is_ok());
        assert!(!result.unwrap());

        let result = state.load(format!("return path.is_absolute('{}')", std::env::current_dir().unwrap().to_str().unwrap().replace("\\", "/"))).eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        let split_result = state.load("return path.split('a/b/c.txt')").eval::<(String, String)>();
        assert!(split_result.is_ok());

        let split_result_unwrapped = split_result.unwrap();
        assert_eq!(split_result_unwrapped.0, "a/b");
        assert_eq!(split_result_unwrapped.1, "c.txt");

        let split_result = state.load("return path.splitext('a/b/c.txt')").eval::<(String, String)>();
        assert!(split_result.is_ok());

        let split_result_unwrapped = split_result.unwrap();
        assert_eq!(split_result_unwrapped.0, "a/b/c");
        assert_eq!(split_result_unwrapped.1, ".txt");
    }
}