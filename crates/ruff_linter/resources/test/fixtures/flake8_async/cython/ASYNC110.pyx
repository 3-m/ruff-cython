import asyncio
import trio

# not-applicable(cdef): cdef functions can't be async, so they can't await
# not-applicable(cpdef): cpdef functions can't be async, so they can't await

# Python baseline
async def python_baseline():
    while True:  # ASYNC110
        await asyncio.sleep(10)


# Cython: the loop condition can be a C expression
async def c_condition():
    cdef int ticks = 0
    while ticks < 10:  # ASYNC110
        await trio.sleep(1)


# Negative case: the sleep isn't awaited
async def not_awaited():
    while True:
        trio.sleep(10)


# Negative case: the loop does other work
async def other_work():
    cdef int ticks = 0
    while True:
        ticks += 1
        await asyncio.sleep(10)


# Negative case: not in a loop
async def no_loop():
    await asyncio.sleep(10)


# Negative case: a synchronous loop
cdef int cdef_loop():
    cdef int i = 0
    while i < 10:
        i += 1
    return i


cdef class WaitClass:
    # Cython: `async def` methods of an extension type
    async def wait(self):
        while True:  # ASYNC110
            await asyncio.sleep(10)

    # Negative case
    cpdef int count(self):
        cdef int i = 0
        while i < 10:
            i += 1
        return i
