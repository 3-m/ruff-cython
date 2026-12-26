import builtins

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    open("file.txt")  # ASYNC230


async def func2():
    builtins.open("file.txt", "r")  # ASYNC230


# Negative case
async def cython_func():
    cdef int x = 5
    pass


# Cython: cdef class with async method
cdef class OpenClass:
    async def async_method(self):
        open("file.txt")  # ASYNC230
