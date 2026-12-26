import subprocess
import os
import asyncio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    subprocess.Popen("foo")  # ASYNC220


async def func2():
    os.spawnl(os.P_NOWAIT, "foo")  # ASYNC220


# Negative case
async def cython_func():
    cdef int mode = 1
    await asyncio.create_subprocess_exec("foo")


# Cython: cdef class with async method
cdef class ProcessClass:
    async def async_method(self):
        subprocess.Popen("foo")  # ASYNC220
