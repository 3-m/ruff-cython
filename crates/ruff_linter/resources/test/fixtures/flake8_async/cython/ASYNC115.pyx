import trio
import anyio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    await trio.sleep(0)  # ASYNC115
    await anyio.sleep(0)  # ASYNC115


# Negative case
async def cython_func():
    cdef int x = 0
    await trio.sleep(x)


# Cython: cdef class with async method
cdef class SleepClass:
    async def async_method(self):
        await trio.sleep(0)  # ASYNC115
