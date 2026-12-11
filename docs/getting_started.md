# Getting Started
To create an EzMake project, you need to create a `make.lua` script inside your project root directory.

Then, open the Lua script and defined your tasks:
```lua
add_task {
    name = "my_task",                      -- Name of the task
    help_text = "This is an example task", -- Description that shows when using --help or -h flags.
    depends = { },                         -- Dependencies, tasks that are required to be run before this task can run.
    action = function(self, base, args)    -- Function to execute
        print("Hello EzMake!")
    end
}
```

You can execute this task with the following console command:
```sh
ezmake my_task
```
You should see this console output:
```
Hello EzMake!
```

When you run `ezmake --help` or `ezmake -h`, you should see this:
```
Usage:                                                                 
ezmake [--|-flags] [task] [task arguments]                             
ezmake [task] [task arguments]                                         
Options:                                                               
--help | -h ==> Show this help message                                 
--project-path | -p <path> ==> Specify base directory of make.lua file.
--module-path | -m <path> ==> Add module search path.
Tasks:
 * my_task => This is an example task
```

If your current directory is not inside the project directory, you can define the project path:
```sh
ezmake my_task --project-path "~/my_project"
# or you can use the short name:
ezmake my_task -p "~/my_project"
```

For more indepth guide on defining tasks, see [Defining Tasks](defining_tasks.md) documentation.
