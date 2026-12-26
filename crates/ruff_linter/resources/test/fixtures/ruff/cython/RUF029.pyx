# Test: RUF029 - unused-async
# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

import asyncio

# Error: async function that doesn't use await (Python baseline)
async def never_awaits():  # RUF029
    x = 5
    return x

# Error: async in Cython context (Python-like at module level)
async def async_no_await_in_cython():  # RUF029
    return 42

# OK: async with await
async def uses_await():
    await asyncio.sleep(1)
    return True

# Cython: async def in cdef class method (def method)
# not-applicable(cdef class): methods of extension types are exempt
cdef class AsyncClass:
    async def async_unused_method(self):
        """async def without await in cdef class method"""
        return 1
    
    async def async_with_await(self):
        """async def with await - should be OK"""
        await asyncio.sleep(0)
        return 2

    async def __aenter__(self):
        return self

    async def __aexit__(self, exc_type, exc_value, traceback):
        return False
