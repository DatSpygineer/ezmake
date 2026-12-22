# Using Modules

With EzMake you can define modules in serveral different ways.
Function `import` takes a string as an argument, which is either pointing to a folder or a lua file.

General syntax:
```lua
local my_module = import "my_module"

my_module.example_function()
```

Inside the module file:
```lua
local my_module = { }

function my_module.example_function()
    print("Hello world!")
end

return my_module
```

You can specify search paths for modules using `-m <path>` or `--module-path <path>` CLI arguments.

> **Note**
>
> Global variables are not transfered to the scope of the root script, if you want to share functions with the root script, you need to return a table from the module script.
>
> **TODO**
>
> Add a way to define global variables in parent scope.

## Importing files

You can import any Lua file as a module:

```lua
local settings = import "settings.lua"

print("Hello " .. settings.name)
```

## Importing folders

If the argument doesn't have the file extension `.lua`, the `import` function will look for a folder that contains a `init.lua` file.

```lua
local settings = import "settings"

print("Hello " .. settings.name)
```

File structure:

```
project
┣╸settings
┃ ┗ init.lua
┗ make.lua
```

## Planned features

### Define variables in global scope

Currently global variables are isolated, and will be only passed to scripts called by the module script.

To solve this problem, the function "export" will be added, which will define a variable in global scope.
If the varable already defined, an error will be set.

```lua
-- settings/init.lua

local<const> PROJECT_NAME = "ezmake"

export("PROJECT_NAME", PROJECT_NAME)
export("PROJECT_VERSION", "1.0") -- Can export values directly
```

```lua
-- make.lua
import "settings"

assert(PROJECT_NAME == "ezmake")
assert(PROJECT_VERSION == "1.0")
```

#### Possible additions

If you want a module to be able to override existing variables, a function could mark a variable "overriddable" for the runtime.

```lua
-- make.lua
SOURCE_FILES = { }

allow_override("SOURCE_FILES")

import "sources"

add_sealed_task {
    name = "build",
    action = function(self, args)
        assert(#SOURCE_FILES > 0, "No sources found!")
        shell { os.getenv("CC"), "-c", table.unpack(SOURCE_FILES), "-o", "test" }
    end
}
```

```lua
-- sources/init.lua
export("SOURCE_FILES", { "main.c", "extras.c" })
```