# cython-rejects: "'yield from' not supported here"
# not-applicable(cdef, cpdef): cython error "Syntax error in C variable declaration"
# PLE1700: yield-from-in-async-function
# `yield from` inside an `async def` is rejected by both Python and Cython; the rule reports it
# before the build does.
async def python_coroutine():
    yield from [1, 2, 3]  # PLE1700


cdef class CythonClass:
    async def method(self):
        yield from [1, 2, 3]  # PLE1700


# OK: a plain generator.
def generator():
    yield from [1, 2, 3]

# Cython: cdef function - cannot be async, no report expected
cdef void cdef_gen():
    pass

# Cython: cpdef with Python-level async (should fire)
class AsyncClass:
    @staticmethod
    async def async_gen():
        yield from [1, 2, 3]  # PLE1700

# OK: cpdef generator without async
cpdef regular_gen():
    yield from [1, 2, 3]
