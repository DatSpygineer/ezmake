--[[
EzMake API reference

This file is primarily for linters to have a reference what functions are defined in the EzMake API.
You can also use this as a cheat-sheet.

]]

--- File path operations.
--- @module path
path = { }

--- Join strings together with path separators between, used by the.
--- Example: `path.join { 'a', 'b', 'c' }`, this will produce "a/b/c".
--- @param params string[] List of strings to join.
--- @return string path Returns the joint path string.
function path.join(params) return "" end

--- Get file name from specified path.
--- Example: `path.filename("a/b/c.txt")`, this will produce "c.txt".
--- @param path string Path to the file or directory to get the name of.
--- @return string filename Returns the file name of the specified path.
function path.filename(path) return "" end

--- Get file stem (file name without extension) from specified path.
--- Example: `path.stem("a/b/c.txt")`, this will produce "c".
--- @param path string Path to the file or directory to get the stem of.
--- @return string stem Returns the stem of the specified path.
function path.stem(path) return "" end

--- Get file extension from specified path, including the leading period.
--- Example: `path.extension("a/b/c.txt")`, this will produce ".txt".
--- @param path string Path to the file to get the extension of.
--- @return string extension Returns the extension of the specified path, or empty string if the path has no extension.
function path.extension(path) return "" end

--- Get the parent directory path from the specified path.
--- Example: `path.parent("a/b/c.txt")`, this will produce "a/b".
--- @param path string Path to the file to get the parent of.
--- @return string parent Returns the parent directory path, or empty string if the specified path is the root.
function path.parent(path) return "" end

--- Get a copy of the specified path with replaced file name.
--- Example: `path.with_filename("a/b/c.txt", "d")`, this will produce "a/b/d.txt".
--- @param path string Path to modify.
--- @param filename string Replacement file name, without extension.
--- @return string new_path Returns a path with the new file name.
function path.with_filename(path, filename) return "" end

--- Get a copy of the specified path with replaced extension.
--- Example: `path.with_extension("a/b/c.txt", "html")`, this will produce "a/b/c.html".
--- @param path string Path to modify.
--- @param extension string Replacement extension.
--- @return string new_path Returns a path with the new extension.
function path.with_extension(path, extension) return "" end

--- Create absolute path out of a relative path.
--- Example: `path.absolute("a/b/c")`, if the current director is "/home/username", then gets "/home/username/a/b/c".
--- @param path string Path to modify.
--- @return string absolute Returns the absolute path.
function path.absolute(path) return "" end

--- Get relative path to a specified root path.
--- @param path string Absolute path to get the relative from.
--- @param root string Root path.
--- @return string relative Returns the relative path.
function path.relative(path, root) return "" end

--- Check if file or directory exists at the specified path.
--- @param path string File path to check.
--- @return bool exists Returns true if the file path exists.
function path.exists(path) return false end

--- Checks if the specified path points to a file.
--- @param path string File path to check.
--- @return bool exists Returns true if the path is pointing to a file.
function path.is_file(path) return false end

--- Checks if the specified path points to a directory.
--- @param path string Directory path to check.
--- @return bool exists Returns true if the path is pointing to a directory.
function path.is_dir(path) return false end

--- Checks if the specified path is relative.
--- @param path string Path to check.
--- @return bool exists Returns true if the path is relative.
function path.is_relative(path) return false end

--- Checks if the specified path is absolute.
--- @param path string Path to check.
--- @return bool exists Returns true if the path is absolute.
function path.is_absolute(path) return false end

--- Checks if the specified path has a file name.
--- @param path string Path to check.
--- @return bool exists Returns true if the path has a file name.
function path.has_filename(path) return false end

--- Checks if the specified path has a file extension.
--- @param path string Path to check.
--- @return bool exists Returns true if the path has a file extension.
function path.has_extension(path) return false end

--- Split input path to a parent directory path and file name with extension.
--- Example: `path.split("a/b/c.txt")`, this will produce strings "a/b" and "c.txt".
--- @param path string Path to slipt.
--- @return string parent The root directory path or empty string if the file has no parent directory.
--- @return string filename File name with extension.
function path.split(path) return "", "" end

--- Split input path by the extension separator.
--- Example: `path.split("a/b/c.txt")`, this will produce strings "a/b/c" and ".txt".
--- @param path string Path to slipt.
--- @return string parent_with_stem The root directory path with the file stem.
--- @return string extension File extension.
function path.splitext(path) return "", "" end

--- Operating system specific functions
--- @module os
os = { }

--- Temporary environment instance
--- @class Env
--- @field chdir fun(self: Env, path: string) Set current directory path, that will be reverted when this environment is popped.
--- @field pop fun(self: Env) Revert to previous environment.

--- File handle
--- @class File
--- @field close fun(self: File) Close the file handle.
--- @field write fun(self: File, data: any) Write value into the file.
--- @field write_line fun(self: File, data: any) Write value into the file with new line added.
--- @field read fun(self: File): string, integer Read the whole file, return the read string and the number of characters read.
--- @field read_line fun(self: File): string, integer Read a single line, return the read string and the number of characters read.
--- @field read_all_lines fun(self: File): string[] Read all lines into an array.
--- @field tell fun(self: File): integer Get the file's current position.
--- @field seek fun(self: File, offset: integer, origin: "Begin" | "beg" | "Current" | "cur" | "End" | "end"): integer Set the current file stream position.
--- @field rewind fun(self: File) Reset the file stream position to the beginning.
--- @field flush fun(self: File) Flush file stream.

--- Get the current working directory path.
--- @return string cwd Returns the current working directory path.
function os.getcwd() return "" end

--- Set the current working directory path.
--- @param path string New working directory path.
function os.chdir(path) end

--- Set or remove environmental variable. You can remove a variable by using 'nil' as value.
--- @param name string Variable name.
--- @param value string? Variable value, if nil, the varaible will be removed.
function os.setenv(name, value) end

--- Get environmental variable.
--- @param path string Variable name.
--- @return string? value Returns the variable's name, or nil if the varible does not exists.
function os.getenv(name) return nil end

--- Push a temporary sets of environmental vaiables.
--- Variable with key "$CWD" will change the current directory path.
--- @param env table Table of environmental variables to set.
--- @return Env env Temporary enviroment instance.
function os.pushenv(env) return { } end

--- Remove file or directory at the specified path.
--- @param path string File entry path.
--- @return bool success Return true if the entry was removed successfully.
function os.remove(path) return false end

--- Remove file or directory at the specified path. Directories will be removed recursivelly.
--- @param path string File entry path.
--- @return bool success Return true if the entry was removed successfully.
function os.remove_all(path) return false end

--- Create new directory, parent directory must exists!
--- @param path string Directory path.
--- @return bool success Return true if the directory was created successfully.
function os.mkdir(path) return false end

--- Create new directory recursivelly.
--- @param path string Directory path.
--- @return bool success Return true if the directory was created successfully.
function os.mkdir_all(path) return false end

--- Copy file or directory.
--- @param src string Source path.
--- @param dst string Destination path.
--- @return bool success Return true if the file or directory was copied successfully.
function os.copy(src, dest) return false end

--- Rename file or directory.
--- @param src string Source path.
--- @param dst string Destination path.
--- @return bool success Return true if the file or directory was renamed/moved successfully.
function os.rename(src, dest) return false end

--- Open or create file at specified path.
--- @param path string File path.
--- @param mode string File Mode.
--- |"'r'" # Read file
--- |"'Read'" # Read file
--- |"'w'" # Truncate and write file
--- |"'Write'" # Truncate and write file
--- |"'a'" # Append to file
--- |"'Append'" # Append to file
--- |"'rw'" # Read or write file
--- |"'ReadWrite'" # Read or write file
--- |"'ra'" # Read or append to file
--- |"'ReadAppend'" # Read or append to file
--- @return File? file Returns the file handle or nil if the file was not open.
function os.open(path, mode) return nil end

--- Check if the current operating system is Windows.
function os.is_windows() return false end
--- Check if the current operating system is Linux.
function os.is_linux() return false end
--- Check if the current operating system is MacOS.
function os.is_macos() return false end
--- Check if the current operating system is Unix.
function os.is_unix() return false end
--- Check if the current operating system is any POSIX system.
function os.is_posix() return false end
--- Get the operating system's name.
function os.name() return "" end
--- Get the operating system's family.
function os.family() return "" end
--- Get the current system architecture
function os.arch() return "" end
--- Get the operating system's native dynamic library extension.
function os.dllext() return "" end
--- Get the operating system's native dynamic library prefix.
function os.dllprefix() return "" end
--- Get the operating system's native executable extension.
function os.exeext() return "" end

--- Import module
--- @param module string Module name, path to a director or script. If pointing to a directory, will look for "init.lua" file inside it.
--- @return any? result Return the object the module returns, or nil if it does not return anything.
function import(module) return nil end

--- Execute a shell command
--- @param args string[] Command line command arguments.
--- @return integer exit_code
function shell(args) return 0 end

-- TODO: Document argparse

--- @class Task
--- @field name string Task name, must be defined.
--- @field help_text string? Help text to show when using -h|--help argument.
--- @field depends string[]? List of dependencies, these are tasks to run before the target task is called.
--- @field action fun(self: Task, base: Task?, args: string[]) Action to execute when the task is called.
--- @field sealed bool If set to 'true', this task cannot be overridden.
--- @field base Task? Reference to the overridden task, this value is automatically set.

--- Create a new task, the task must be unique, throws an error if already defined.
--- @param params Task Table with initial values used for the task.
--- @return Task? task Returns the newly created task, can be nil on failure.
function add_task(params) return nil end

--- Create a new task with sealed flag forced to 'true', the task must be unique, throws an error if already defined.
--- @param params Task Table with initial values used for the task.
--- @return Task? task Returns the newly created task, can be nil on failure.
function add_task_sealed(params) return nil end

--- Create a new task, or override existing task.
--- @param params Task Table with initial values used for the task.
--- @return Task? task Returns the newly created task, can be nil on failure.
function add_task_override(params) return nil end

--- Get task by name.
--- @param name string Name of the task to get.
--- @return Task? task Returns the referenced task if exists, otherwise returns nil.
function get_task(name) return nil end

--- Get task and execute it.
--- @param name string Name of the task to execute.
--- @param args string[] Task arguments.
function run_task(name, args) end

--- Get all registered tasks.
--- @return Table[string, Task] tasks Return a table of all available tasks.
function get_all_tasks() return { } end

--- Path to the currently executed script
--- @type string
current_script_path = ""

--- Path to the script executed the current script, set to nil if this is the root script.
--- @type string?
parent_script_path = ""

--- Root directory path of the current project.
--- @type string
project_root_path = ""