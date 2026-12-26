import trio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    trio.open_file("foo")  # ASYNC105
    trio.sleep(5)  # ASYNC105
    trio.sleep_forever()  # ASYNC105


# Negative case - awaited call
async def cython_func():
    await trio.sleep(5)


# Cython: cdef class with async method
cdef class TrioClass:
    async def async_method(self):
        trio.sleep(5)  # ASYNC105
