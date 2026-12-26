use std::path::PathBuf;
use std::process::exit;
use mlua::{Function, Table, Value};
use crate::lua_handler::LuaHandler;

mod lua_handler;
mod lua_paths_module;
mod lua_os_module;
mod lua_tasks;

fn print_help() {
    println!("ezmake v{}", env!("CARGO_PKG_VERSION"));
    println!(
        r#"Usage:
           ezmake [--|-flags] [task] [task arguments]
           ezmake [task] [task arguments]
           Options:
           --help | -h ==> Show this help message
           --project-path | -p <path> ==> Specify base directory of make.lua file.
           --module-path | -m <path> ==> Add module search path.
       "#);
}

fn main() {
    match LuaHandler::new() {
        Ok(mut lua) => {
            let mut task: Option<String> = None;
            let mut script_base_dir: PathBuf = std::env::current_dir().unwrap();
            let mut show_help = false;
            let mut parsed_arg_count = 0usize;
            let mut next_project_path = false;
            let mut next_module_path = false;

            let search_paths_table = lua.state().create_table()
                .expect("Failed to create table '__module_paths_search_paths'");
            if let Some(exe_basedir) = std::env::current_exe().unwrap().parent() {
                if let Ok(module_path) = exe_basedir.join("modules").into_string() {
                script_base_dir.push(module_path);
                }
            }
            lua.state().globals().set("__module_paths_search_paths", search_paths_table)
                .expect("Failed to create table '__module_paths_search_paths'");

            let args = std::env::args().collect::<Vec<String>>();
            for arg in &args[1..] {
                if next_project_path {
                    match PathBuf::from(arg).canonicalize() {
                        Ok(path) => {
                            script_base_dir = path;
                            if !script_base_dir.exists() {
                                eprintln!("Cannot find project base directory '{}'", script_base_dir.display());
                                exit(1);
                            }
                        },
                        Err(_) => {
                            eprintln!("Cannot find project base directory '{}/{}'", std::env::current_dir().unwrap().display(), arg);
                            exit(1);
                        }
                    }
                    next_project_path = false;
                } else if next_module_path {
                    if let Ok(search_paths_table_glob) = lua.state().globals().get::<Table>("__module_paths_search_paths") {
                        if let Err(e) = search_paths_table_glob.push(arg.clone()) {
                            eprintln!("Failed to add module path '{}': '{}'", arg, e);
                            exit(1);
                        }
                    }
                    next_module_path = false;
                } else {
                    if arg == "-h" || arg == "--help" {
                        show_help = true;
                    } else if arg == "-p" || arg == "--project-path" {
                        next_project_path = true;
                    } else if arg == "-m" || arg == "--module-path" {
                        next_module_path = true;
                    } else {
                        task = Some(arg.clone());
                        parsed_arg_count += 1;
                        break;
                    }
                }

                parsed_arg_count += 1;
            }

            if next_project_path {
                eprintln!("Expected a path after argument '-p' or '--project-path'");
                exit(1);
            }
            if next_module_path {
                eprintln!("Expected a path after argument '-m' or '--module-path'");
                exit(1);
            }

            let task_arguments = args[parsed_arg_count..].to_vec();

            let script_path = script_base_dir.join("make.lua");

            if !script_path.exists() {
                eprintln!("Cannot find script 'make.lua' in directory '{}'", script_base_dir.display());
                exit(1);
            }

            lua.state().globals().set("project_root_path", script_base_dir.to_str().unwrap().to_string()).expect("Failed to define global 'project_root_path'");

            match lua.load::<Value>(&script_path) {
                Ok(_) => {
                    if show_help {
                        print_help();
                        match lua.state().globals().get::<Table>("__tasks") {
                            Ok(tasks) => {
                                println!("Tasks:");
                                for pair in tasks.pairs::<String, Table>() {
                                    let pair_unwrap = pair.unwrap();
                                    let name = pair_unwrap.0;
                                    let help_text = pair_unwrap.1.get::<String>("help_text").unwrap_or(String::new());
                                    if help_text.is_empty() {
                                        println!(" * {}", name);
                                    } else {
                                        println!(" * {} => {}", name, help_text);
                                    }
                                }
                            },
                            Err(_) => ()
                        }
                        exit(0);
                    }

                    match lua.state().globals().get::<Function>("run_task") {
                        Ok(run_fn) => {
                            match run_fn.call::<()>((task, task_arguments)) {
                                Ok(_) => (),
                                Err(e) => {
                                    eprintln!("{}", e);
                                    exit(1);
                                }
                            }
                        },
                        Err(e) => {
                            eprintln!("{}", e);
                            exit(1);
                        }
                    }
                },
                Err(e) => {
                    eprintln!("{}", e);
                    exit(1);
                }
            }
        },
        Err(e) => {
            eprintln!("{}", e);
            exit(1);
        }
    }
}
