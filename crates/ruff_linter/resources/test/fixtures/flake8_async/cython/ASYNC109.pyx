import asyncio

# not-applicable(cdef): cdef functions can't be async, so the rule never applies
# not-applicable(cpdef): cpdef functions can't be async, so the rule never applies

# Python baseline
async def python_baseline(timeout):  # ASYNC109
    pass


# C-typed parameters of an `async def` are still timeout parameters
async def typed_timeout(double timeout):  # ASYNC109
    pass


# Negative case: not async
def sync_def(timeout):
    pass


# Negative cases: `cdef` and `cpdef` functions can't be async
cdef int cdef_with_timeout(int timeout):
    return timeout


cpdef int cpdef_with_timeout(int timeout):
    return timeout


# Negative case: an async function without a `timeout` parameter
async def no_timeout(deadline):
    pass


cdef class TimeoutClass:
    # Cython: `async def` methods of an extension type
    async def async_method(self, timeout):  # ASYNC109
        pass

    async def typed_async_method(self, double timeout):  # ASYNC109
        pass

    # Negative cases: synchronous methods
    def sync_method(self, timeout):
        pass

    cpdef int cpdef_method(self, int timeout):
        return timeout

    cdef int cdef_method(self, int timeout):
        return timeout
