import subprocess
import os
import asyncio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    subprocess.run("foo")  # ASYNC221


async def func2():
    subprocess.call("bar")  # ASYNC221


async def func3():
    os.system("cmd")  # ASYNC221


# Negative case
async def cython_func():
    cdef int x = 5
    await asyncio.create_subprocess_exec("baz")


# Cython: cdef class with async method
cdef class RunProcessClass:
    async def async_method(self):
        subprocess.run("foo")  # ASYNC221
