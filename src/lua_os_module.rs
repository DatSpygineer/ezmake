use std::{env, fs};
use std::collections::HashMap;
use std::fs::{metadata, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::linux::raw::stat;
use std::path::PathBuf;
use std::str::FromStr;
use mlua::{Error, FromLuaMulti, Lua, LuaString, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use mlua::prelude::{LuaError, LuaResult};

#[derive(Copy, Clone, Debug)]
enum LuaFileMode {
    Read,
    Write,
    Append,
    ReadWrite,
    ReadAppend
}
impl LuaFileMode {
    pub fn can_read(&self) -> bool {
        match self {
            LuaFileMode::Read => true,
            LuaFileMode::Write => false,
            LuaFileMode::Append => false,
            LuaFileMode::ReadWrite => true,
            LuaFileMode::ReadAppend => true,
        }
    }
    pub fn can_write(&self) -> bool {
        match self {
            LuaFileMode::Read => false,
            LuaFileMode::Write => true,
            LuaFileMode::Append => true,
            LuaFileMode::ReadWrite => true,
            LuaFileMode::ReadAppend => true,
        }
    }
}
impl FromStr for LuaFileMode {
    type Err = LuaError;
    fn from_str(mode: &str) -> Result<Self, Self::Err> {
        match mode {
            "Read" | "r" => Ok(LuaFileMode::Read),
            "Write" | "w" => Ok(LuaFileMode::Write),
            "Append" | "a" => Ok(LuaFileMode::Append),
            "ReadWrite" | "rw" => Ok(LuaFileMode::ReadWrite),
            "ReadAppend" | "ra" => Ok(LuaFileMode::ReadAppend),
            _ => Err(LuaError::RuntimeError(format!("Enum 'FileMode' has no such element '{}'", mode)))
        }
    }
}

struct LuaFile {
    file: Option<File>,
    mode: LuaFileMode
}
impl UserData for LuaFile {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method_mut(MetaMethod::Close, |_, this, _: ()| -> LuaResult<()> {
            if let Some(file) = this.file.take() {
                drop(file);
            }
            Ok(())
        });
        methods.add_method_mut(MetaMethod::Concat, |_, this, value: Value| -> LuaResult<()> {
            if this.mode.can_write() {
                if let Some(file) = this.file.as_mut().take() {
                    match value.to_string() {
                        Ok(str) => {
                            match file.write_all(str.as_bytes()) {
                                Ok(_) => Ok(()),
                                Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                            }
                        },
                        Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                    }
                } else {
                    Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not writable".to_string()))
            }
        });
        methods.add_method_mut("close", |_, this, _: ()| -> LuaResult<()> {
            if let Some(file) = this.file.take() {
                drop(file);
            }
            Ok(())
        });
        methods.add_method_mut("write", |_, this, value: Value| -> LuaResult<()> {
            if let Some(file) = this.file.as_mut() {
                match value.to_string() {
                    Ok(str) => {
                        match file.write_all(str.as_bytes()) {
                            Ok(_) => Ok(()),
                            Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                        }
                    },
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("write_line", |_, this, value: Value| -> LuaResult<()> {
            if let Some(file) = this.file.as_mut() {
                match value.to_string() {
                    Ok(str) => {
                        let str_nl = format!("{}\n", str);
                        match file.write_all(str_nl.as_bytes()) {
                            Ok(_) => Ok(()),
                            Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                        }
                    },
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("read", |_, this, _: ()| -> LuaResult<(String, usize)> {
            if let Some(file) = this.file.as_mut() {
                let mut buf = String::new();
                match file.read_to_string(&mut buf) {
                    Ok(len) => Ok((buf, len)),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("read_line", |_, this, _: ()| -> LuaResult<(String, usize)> {
            if let Some(file) = this.file.as_mut() {
                let mut buf = String::new();
                let mut stream = BufReader::new(file);
                match stream.read_line(&mut buf) {
                    Ok(len) => Ok((buf, len)),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("read_all_lines", |_, this, _: ()| -> LuaResult<Vec<String>> {
            if let Some(file) = this.file.as_mut() {
                let mut buf = Vec::new();
                for line in BufReader::new(file).lines() {
                    if let Ok(line) = line {
                        buf.push(line);
                    }
                }
                Ok(buf)
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("tell", |_, this, _: ()| -> LuaResult<u64> {
            if let Some(file) = this.file.as_mut() {
                match file.stream_position() {
                    Ok(pos) => Ok(pos),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                Err(LuaError::RuntimeError("File is not open or is invalid".to_string()))
            }
        });
        methods.add_method_mut("seek", |_, this, args: (i64, String)| -> LuaResult<u64> {
            let pos = args.0;
            let origin = args.1;
            if let Some(file) = this.file.as_mut() {
                let seek_from = match origin.as_str() {
                    "Begin" | "beg" => { SeekFrom::Start(pos as u64) },
                    "Current" | "cur" => { SeekFrom::Current(pos) }
                    "End" | "end" => { SeekFrom::End(pos) }
                    _ => { return Err(LuaError::RuntimeError(format!("Invalid seek origin '{}'", origin))); }
                };
                match file.seek(seek_from) {
                    Ok(pos) => Ok(pos),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                return Err(LuaError::RuntimeError("File is not open or is invalid".to_string()));
            }
        });
        methods.add_method_mut("rewind", |_, this, _:()| -> LuaResult<()> {
            if let Some(file) = this.file.as_mut() {
                match file.rewind() {
                    Ok(_) => Ok(()),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                return Err(LuaError::RuntimeError("File is not open or is invalid".to_string()));
            }
        });
        methods.add_method_mut("flush", |_, this, _:()| -> LuaResult<()> {
            if let Some(file) = this.file.as_mut() {
                match file.flush() {
                    Ok(_) => Ok(()),
                    Err(e) => Err(LuaError::RuntimeError(e.to_string()))
                }
            } else {
                return Err(LuaError::RuntimeError("File is not open or is invalid".to_string()));
            }
        });
    }
}

fn lua_os_getcwd(_: &Lua, (): ()) -> LuaResult<String> {
    match env::current_dir() {
        Ok(cwd) => Ok(cwd.into_string().unwrap()),
        Err(_) => Ok(String::from(""))
    }
}
fn lua_os_chdir(_: &Lua, path: String) -> LuaResult<()> {
    env::set_current_dir(path)?;
    Ok(())
}
fn lua_os_setenv(_: &Lua, args: (String, Value)) -> LuaResult<()> {
    let name = args.0;
    let value = args.1;
    if value.is_null() {
        unsafe { env::remove_var(name) };
    } else {
        match value.to_string() {
            Ok(value) => unsafe { env::set_var(name, value) },
            Err(e) => return Err(LuaError::RuntimeError(e.to_string()))
        }
    }
    Ok(())
}
fn lua_os_getenv(lua: &Lua, name: String) -> LuaResult<Value> {
    match env::var(name) {
        Ok(val) => Ok(Value::String(lua.create_string(&val)?)),
        Err(_) => Ok(Value::Nil)
    }
}
fn lua_os_pushenv(lua: &Lua, args: Table) -> LuaResult<Table> {
    let prev_env = lua.create_table()?;
    for pair in args.pairs::<String, Value>() {
        let (key, value) = pair?;
        if key == "$CWD" {
            prev_env.set(key, env::current_dir()?.into_string().unwrap())?;
            env::set_current_dir(value.to_string()?)?;
        } else {
            match env::var(key.as_str()) {
                Ok(value) => prev_env.set(key.clone(), value)?,
                Err(_) => prev_env.set(key.clone(), Value::Nil)?,
            }
            if value.is_null() {
                unsafe { env::remove_var(key) };
            } else {
                unsafe { env::set_var(key, value.to_string()?) };
            }
        }
    }
    let prev_env_unwind_fn = |lua: &Lua, this: Table| -> LuaResult<()> {
        for pair in this.pairs::<String, Value>() {
            let (key, value) = pair?;
            if key == "$CWD" {
                env::set_current_dir(value.to_string()?)?;
            } else {
                if value.is_null() {
                    unsafe { env::remove_var(key) };
                } else {
                    unsafe { env::set_var(key, value.to_string()?) };
                }
            }
        }
        Ok(())
    };
    let prev_env_chdir = |lua: &Lua, args: (Table, String)| -> LuaResult<()> {
        let this = args.0;
        let value = args.1;
        if !this.contains_key("$CWD").unwrap_or(false) {
            this.set("$CWD", env::current_dir()?.into_string().unwrap())?;
        }
        match env::set_current_dir(value) {
            Ok(_) => Ok(()),
            Err(e) => Err(LuaError::RuntimeError(e.to_string()))
        }
    };

    prev_env.set("pop", lua.create_function(prev_env_unwind_fn)?)?;
    prev_env.set("chdir", lua.create_function(prev_env_chdir)?)?;

    let prev_env_mt = lua.create_table()?;
    prev_env_mt.set("__close", lua.create_function(prev_env_unwind_fn)?)?;
    prev_env.set_metatable(Some(prev_env_mt))?;
    Ok(prev_env)
}

fn lua_os_remove(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    if path_buf.is_dir() {
        Ok(fs::remove_dir(path_buf).is_ok())
    } else {
        Ok(fs::remove_file(path_buf).is_ok())
    }
}
fn lua_os_remove_all(_: &Lua, path: String) -> LuaResult<bool> {
    let path_buf = PathBuf::from(path);
    if path_buf.is_dir() {
        Ok(fs::remove_dir_all(path_buf).is_ok())
    } else {
        Ok(fs::remove_file(path_buf).is_ok())
    }
}
fn lua_os_mkdir(_: &Lua, path: String) -> LuaResult<bool> {
    Ok(fs::create_dir(path).is_ok())
}
fn lua_os_mkdir_all(_: &Lua, path: String) -> LuaResult<bool> {
    Ok(fs::create_dir_all(path).is_ok())
}

fn lua_os_copy(_: &Lua, args: (String, String)) -> LuaResult<bool> {
    let src = args.0;
    let dest = args.1;
    Ok(fs::copy(src, dest).is_ok())
}
fn lua_os_rename(_: &Lua, args: (String, String)) -> LuaResult<bool> {
    let src = args.0;
    let dest = args.1;
    Ok(fs::rename(src, dest).is_ok())
}

fn lua_os_open(_: &Lua, args: (String, String)) -> LuaResult<LuaFile> {
    let path = args.0;
    let mode = args.1.as_str().parse::<LuaFileMode>()?;

    let file = match mode {
        LuaFileMode::Read => OpenOptions::new().read(true).open(path)?,
        LuaFileMode::Write => OpenOptions::new().write(true).create(true).open(path)?,
        LuaFileMode::Append => OpenOptions::new().append(true).open(path)?,
        LuaFileMode::ReadWrite => OpenOptions::new().read(true).write(true).create(true).open(path)?,
        LuaFileMode::ReadAppend => OpenOptions::new().read(true).append(true).open(path)?
    };
    Ok(LuaFile { file: Some(file), mode })
}

fn lua_os_is_windows(_: &Lua, _: ()) -> LuaResult<bool> {
    Ok(cfg!(target_os = "windows"))
}
fn lua_os_is_linux(_: &Lua, _: ()) -> LuaResult<bool> {
    Ok(cfg!(target_os = "linux"))
}
fn lua_os_is_macos(_: &Lua, _: ()) -> LuaResult<bool> {
    Ok(cfg!(target_os = "macos"))
}
fn lua_os_is_unix(_: &Lua, _: ()) -> LuaResult<bool> {
    Ok(cfg!(unix))
}
fn lua_os_is_posix(_: &Lua, _: ()) -> LuaResult<bool> {
    Ok(cfg!(unix) || cfg!(target_os = "linux") || cfg!(target_os = "macos"))
}
fn lua_os_name(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::OS))
}
fn lua_os_family(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::FAMILY))
}
fn lua_os_arch(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::ARCH))
}
fn lua_os_dllext(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::DLL_EXTENSION))
}
fn lua_os_dllprefix(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::DLL_PREFIX))
}
fn lua_os_exeext(_: &Lua, _: ()) -> LuaResult<String> {
    Ok(String::from(env::consts::EXE_EXTENSION))
}

pub fn lua_os_register(state: &Lua) -> LuaResult<()> {
    let os_module = state.create_table()?;
    os_module.set("getcwd", state.create_function(lua_os_getcwd)?)?;
    os_module.set("chdir", state.create_function(lua_os_chdir)?)?;

    os_module.set("setenv", state.create_function(lua_os_setenv)?)?;
    os_module.set("getenv", state.create_function(lua_os_getenv)?)?;
    os_module.set("pushenv", state.create_function(lua_os_pushenv)?)?;

    os_module.set("remove", state.create_function(lua_os_remove)?)?;
    os_module.set("remove_all", state.create_function(lua_os_remove_all)?)?;
    os_module.set("mkdir", state.create_function(lua_os_mkdir)?)?;
    os_module.set("mkdir_all", state.create_function(lua_os_mkdir_all)?)?;

    os_module.set("copy", state.create_function(lua_os_copy)?)?;
    os_module.set("move", state.create_function(lua_os_rename)?)?;

    os_module.set("open", state.create_function(lua_os_open)?)?;

    os_module.set("is_windows", state.create_function(lua_os_is_windows)?)?;
    os_module.set("is_linux", state.create_function(lua_os_is_linux)?)?;
    os_module.set("is_macos", state.create_function(lua_os_is_macos)?)?;
    os_module.set("is_unix", state.create_function(lua_os_is_unix)?)?;
    os_module.set("is_posix", state.create_function(lua_os_is_posix)?)?;

    os_module.set("name", state.create_function(lua_os_name)?)?;
    os_module.set("family", state.create_function(lua_os_family)?)?;
    os_module.set("arch", state.create_function(lua_os_arch)?)?;
    os_module.set("dllext", state.create_function(lua_os_dllext)?)?;
    os_module.set("dllprefix", state.create_function(lua_os_dllprefix)?)?;
    os_module.set("exeext", state.create_function(lua_os_exeext)?)?;

    state.globals().set("os", os_module)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::fs::File;
    use std::env;
    use std::io::{Read, Write};
    use crate::lua_handler::LuaHandler;

    #[test]
    fn test_lua_os_module() {
        let cwd_original = env::current_dir().unwrap();
        fs::create_dir_all("test").unwrap();
        env::set_current_dir("test").unwrap();

        let lua = LuaHandler::new().unwrap();
        let state = lua.state();

        let result = state.load("return os.getcwd()").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), env::current_dir().unwrap());

        let cwd = env::current_dir().unwrap();
        let result = state.load("os.chdir('..')").exec();
        assert!(result.is_ok());
        assert_eq!(env::current_dir().unwrap(), cwd.parent().unwrap());
        env::set_current_dir(cwd).unwrap();

        unsafe { env::set_var("TEST", "VALUE"); }
        let result = state.load("return os.getenv('TEST')").eval::<String>();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), env::var("TEST").unwrap());

        let result = state.load("os.setenv('TEST', '123'); return os.getenv('TEST') == '123'").eval::<bool>();
        assert!(result.is_ok());
        assert!(result.unwrap());

        fs::create_dir("test");
        let result = state.load(
            r#"
            local original_value = os.getenv('TEST')
            do
                local env <close> = os.pushenv { TEST = 'TestValue' }
                assert(os.getenv('TEST') == 'TestValue', 'Variable \'TEST\' was not set!')
            end
            assert(os.getenv('TEST') == original_value, 'Variable \'TEST\' was not recovered!')

            local original_cwd = os.getcwd()
            local test_cwd = path.join { original_cwd, 'test' }
            do
                local env <close> = os.pushenv { ["$CWD"] = test_cwd }
                assert(os.getcwd() == test_cwd, 'Current working directory was not set')
            end
            assert(os.getcwd() == original_cwd, 'Current working directory was not recovered')
            "#
        ).exec();
        assert!(result.is_ok(), "{}", result.unwrap_err());

        let result = state.load("return os.remove('test')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_err() || !test_exists.unwrap());

        fs::create_dir_all("test/test2").unwrap();
        let result = state.load("return os.remove('test')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(!result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        let result = state.load("return os.remove_all('test')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_err() || !test_exists.unwrap());

        let mut file = File::create("test.txt").unwrap();
        file.write_all("hello".as_bytes()).unwrap();

        let result = state.load("return os.remove('test.txt')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test.txt");
        assert!(test_exists.is_err() || !test_exists.unwrap());

        let result = state.load("return os.mkdir('test')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        fs::remove_dir("test").unwrap();

        let result = state.load("return os.mkdir('test/test2')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(!result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_err() || !test_exists.unwrap());
        let test_exists = fs::exists("test/test2");
        assert!(test_exists.is_err() || !test_exists.unwrap());

        let result = state.load("return os.mkdir_all('test/test2')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test");
        assert!(test_exists.is_ok() && test_exists.unwrap());
        let test_exists = fs::exists("test/test2");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        fs::remove_dir_all("test").unwrap();

        let mut file = File::create("test.txt").unwrap();
        file.write_all("hello".as_bytes()).unwrap();

        let result = state.load("return os.copy('test.txt', 'test2.txt')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test.txt");
        assert!(test_exists.is_ok() && test_exists.unwrap());
        let test_exists = fs::exists("test2.txt");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        fs::remove_file("test2.txt").unwrap();

        let result = state.load("return os.move('test.txt', 'test2.txt')").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert!(result.unwrap());
        let test_exists = fs::exists("test.txt");
        assert!(test_exists.is_err() || !test_exists.unwrap());
        let test_exists = fs::exists("test2.txt");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        fs::remove_file("test2.txt").unwrap();

        let result = state.load(
            r#"
            do
                local file <close> = os.open('test.txt', 'w')
                file:write('Hello')
                file:write_line(' world!')
            end
            "#
        ).exec();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        let test_exists = fs::exists("test.txt");
        assert!(test_exists.is_ok() && test_exists.unwrap());

        let mut file = File::open("test.txt").unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "Hello world!\n");

        let result = state.load(
            r#"
            do
                local file <close> = os.open('test.txt', 'a')
                file:write_line('Hallo!')
            end
            "#
        ).exec();
        assert!(result.is_ok(), "{}", result.unwrap_err());

        let mut file = File::open("test.txt").unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "Hello world!\nHallo!\n");

        let result = state.load(
            r#"
            do
                local file <close> = os.open('test.txt', 'r')
                assert(file:tell() == 0, 'File shall start at position 0')
                local text, len = file:read_line()
                assert(text == 'Hello world!\n', 'First line not matching sample text \'Hello world!\', got \'' .. text .. '\'')
                assert(len == #text, 'Return value of \'read_line\' \'len\' does not match the length of the read string')

                file:seek(0, 'beg')

                local lines = file:read_all_lines()
                assert(#lines == 2, "Expected 2 lines, got " .. #lines)
                assert(lines[1] == "Hello world!", "Expected string 'Hello world!', got '" .. lines[1] .. "'")
                assert(lines[2] == "Hallo!", "Expected string 'Hallo', got '" .. lines[2] .. "'")

                file:seek(14, 'beg')
                file:seek(13, 'cur')
                assert(file:tell() == 27)
                file:seek(0, 'end')
                local sample_text = "Hello world!\nHallo!\n"
                len = #sample_text
                assert(file:tell() == len, "Expected file stream position " .. len .. ", got " .. file:tell())

                _, len = file:read()
                assert(len == 0, "Expect to read nothing at the end of the file")

                file:rewind()
                assert(file:tell() == 0, "Expected position 0 after calling 'rewind'")

                text, len = file:read()
                assert(len == #text, "Expected read length to match the string length! (Expected " .. #text .. ", returned length is " .. len .. ")")
                assert(text == sample_text, "Expected read text to match the sample text. Read '" .. text .. "', expected '" .. sample_text .. "'")

                file:seek(13, 'beg')
                text, len = file:read()
                assert(text == "Hallo!\n", "Expected text 'Hallo!\n', got '" .. text .. "'")
            end
            "#
        ).exec();
        assert!(result.is_ok(), "{}", result.unwrap_err());

        env::set_current_dir(cwd_original).unwrap();
        fs::remove_dir_all("test").unwrap();
        
        let result = state.load("return os.is_windows()").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert_eq!(result.unwrap(), cfg!(target_os = "windows"));
        let result = state.load("return os.is_linux()").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert_eq!(result.unwrap(), cfg!(target_os = "linux"));
        let result = state.load("return os.is_macos()").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert_eq!(result.unwrap(), cfg!(target_os = "macos"));
        let result = state.load("return os.is_unix()").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert_eq!(result.unwrap(), cfg!(unix));
        let result = state.load("return os.is_posix()").eval::<bool>();
        assert!(result.is_ok(), "{}", result.unwrap_err());
        assert_eq!(result.unwrap(), cfg!(unix));
    }
}