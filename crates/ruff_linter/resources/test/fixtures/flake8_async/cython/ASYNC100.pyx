import anyio
import asyncio
import trio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def python_baseline():
    with trio.fail_after():  # ASYNC100
        pass


async def python_baseline2():
    with asyncio.timeout(7):  # ASYNC100
        print("no checkpoint")


# Negative case - has checkpoint, no violation
async def python_negative():
    with trio.fail_after():
        await asyncio.sleep(0)


# Cython: cdef class with async method
cdef class CythonClass:
    async def async_method(self):
        with trio.fail_after():  # ASYNC100
            pass
