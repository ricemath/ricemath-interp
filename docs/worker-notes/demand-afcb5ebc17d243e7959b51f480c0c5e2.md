I will fix the reported static typing error in tools/check_assistant.py.
I will preserve the assistant catalogue and checker behavior and inspect the repository rules first.
I will run focused assistant checks and the applicable Python lint commands; the whole gate is reserved for the factory.
Reproduced both pyright errors on the unchanged checker. Replaced direct dynamic attribute access with getattr after the existing hasattr guard, preserving record conversion behavior.
