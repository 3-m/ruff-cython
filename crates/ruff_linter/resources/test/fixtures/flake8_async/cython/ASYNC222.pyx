import os

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    os.wait()  # ASYNC222


async def func2():
    os.waitpid(123)  # ASYNC222


# Negative case
async def cython_func():
    cdef int pid = 456
    pass


# Cython: cdef class with async method
cdef class WaitClass:
    async def async_method(self):
        os.wait()  # ASYNC222
