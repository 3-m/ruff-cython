# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

async def async_func():
    # Should trigger
    x = input("prompt: ")  # ASYNC250
    
# Negative case - not async
def regular_func():
    x = input("prompt: ")


# Cython: cdef class with async method
cdef class InputClass:
    async def async_method(self):
        x = input("prompt: ")  # ASYNC250
