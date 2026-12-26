# RUF006: asyncio-dangling-task

import asyncio

async def some_coro(param: int) -> None:
    await asyncio.sleep(1)

# Python: Should fire: task not stored in variable
async def bad_create_tasks():
    for i in range(10):
        # Should fire: return value not stored
        asyncio.create_task(some_coro(param=i))  # RUF006

# Python: Should fire: task not stored
async def bad_ensure_future():
    asyncio.ensure_future(some_coro(param=0))  # RUF006

# Python: Valid: task stored in variable
async def good_create_tasks():
    for i in range(10):
        task = asyncio.create_task(some_coro(param=i))  # RUF006

# Python: Valid: task stored in collection
background_tasks = set()

async def good_with_collection():
    for i in range(10):
        task = asyncio.create_task(some_coro(param=i))
        background_tasks.add(task)

# Cython: Python-level async function
async def cython_async():
    # Should fire: task not stored
    asyncio.create_task(some_coro(param=0))  # RUF006
    
    # Valid: stored
    task = asyncio.create_task(some_coro(param=1))
    return task

# cdef class: async methods are allowed in Python context
cdef class MyClass:
    async def async_method(self):
        # Should fire: task not stored
        asyncio.create_task(some_coro(param=0))  # RUF006
        
        # Valid: stored
        task = asyncio.create_task(some_coro(param=1))
        return task

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"
