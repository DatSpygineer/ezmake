local my_module = import "my_module"

add_task {
	name = "before_test",
	help_text = "Runs before task 'test'",
	action = function(self, base, args)
		print("Hello from 'before_test'!")
	end
}

add_task {
	name = "test",
	help_text = "This is a test task",
	depends = { "before_test" },
	action = function(self, base, args)
		print("Hello " .. my_module.NAME .. "!")
	end
}