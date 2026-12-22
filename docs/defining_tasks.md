# Defining Tasks
## Basics
You can define tasks using the `add_task` function and pass a table with the parameters seen in the example:
```lua
add_task {
    name = "my_task",                      -- Name of the task
    help_text = "This is an example task", -- Description that shows when using --help or -h flags. (Optional)
    depends = { },                         -- Dependencies, tasks that are required to be run before this task can run. (Optional)
    action = function(self, base, args)    -- Function to execute
        print("Hello EzMake!")
    end
}
```
Only `name` and `action` parameters are mendatory, the rest are optional.

Tasks can be overwritten, if you want to avoid that, you can mark your task "sealed".
There are two ways to do this:
```lua
-- You can either add parameter "sealed", and set it to "true"
add_task {
    name = "my_task",
    action = function(self, base, args)
        print("Hello EzMake!")
    end,
    sealed = true
}
-- Or use function "add_task_sealed"
add_task_sealed {
    name = "my_task",
    action = function(self, base, args)
        print("Hello EzMake!")
    end
}
-- And overriding will throw an exception
add_task_override {
    name = "my_task",
    action = function(self, base, args)
        print("Good bye EzMake!")
    end
}
```

## Overriding tasks

You can define frequently used tasks in a module, and override it inside the projects.

```lua
-- api.lua

add_task {
    name = "clean",
    help_text = "Clean build artifacts",
    action = function(self, base, args)
        for _, p in ipairs(path.glob(path.join { project_root_dir(), "build", "*.o" })) do
            os.remove(p)
        end
    end
}

-- make.lua

add_task_override {
    name = "clean",
    -- When "help_text" is not defined, will inherit it from the base task --
    -- Same with "depends" --
    action = function(self, base, args)
        for _, p in ipairs(path.glob(path.join { project_root_dir(), "generated", "*.c" })) do
            os.remove(p)
        end

        base:action(nil, args) -- call to base task action
    end
}

```

If you want to prevent your tasks to be overridden, you can defined them as "sealed".
Sealed functions does not have argument "base".

```lua
add_task_sealed {
    name = "example",
    action = function(self, args)
        print("Hello world!")
    end
}
```

When calling `add_task_override` with the same name as the sealed task, you'll get a task redefinition error.