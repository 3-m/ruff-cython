from contextlib import asynccontextmanager

# not-applicable(cdef): cdef functions can't be generators, so they can't yield
# not-applicable(cpdef): cpdef functions can't be generators, so they can't yield

# Python baseline
async def python_baseline():
    with open(""):
        yield  # ASYNC119


# Cython: a typed local inside the async generator
async def typed_local():
    cdef int i = 0
    with open(""):
        yield i  # ASYNC119


# Negative case: the yield is outside the `with` block
async def yield_outside_with():
    yield
    with open(""):
        pass
    yield


# Negative case: `asynccontextmanager` handles cleanup
@asynccontextmanager
async def safe_generator():
    with open(""):
        yield


# Negative case: a synchronous generator
def sync_generator():
    with open(""):
        yield


cdef class GeneratorClass:
    # Cython: async generator methods of an extension type
    async def method(self):
        with open(""):
            yield  # ASYNC119

    # Negative case: the yield isn't inside a `with` block
    async def outside_with(self):
        yield
