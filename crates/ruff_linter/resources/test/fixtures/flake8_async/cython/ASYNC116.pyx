import trio
import anyio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    await trio.sleep(86401)  # ASYNC116


async def func2():
    await anyio.sleep(100000)  # ASYNC116


# Negative case
async def cython_func():
    cdef int x = 90000
    await trio.sleep(x)


# Cython: cdef class with async method
cdef class LongSleepClass:
    async def async_method(self):
        await trio.sleep(86401)  # ASYNC116
