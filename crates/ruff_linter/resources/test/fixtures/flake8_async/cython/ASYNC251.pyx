import time
import asyncio

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline - async def with time.sleep
async def python_async_baseline():
    time.sleep(1)  # ASYNC251


# Python negative case - non-async def with time.sleep
def python_non_async():
    time.sleep(1)  # OK


# Cython cdef class with async methods
cdef class CythonClass:
    # Regular def async method (async is a Python-only feature in Cython methods)
    async def async_method(self):
        time.sleep(1)  # ASYNC251

    # Non-async cdef method (negative case)
    cdef sync_cdef_method(self):
        time.sleep(1)  # OK

    # Non-async def method (negative case)
    def sync_method(self):
        time.sleep(1)  # OK
