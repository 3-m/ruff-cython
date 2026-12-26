import urllib
import requests
import httpx

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

# Python baseline
async def func():
    urllib.request.urlopen("http://example.com").read()  # ASYNC210


async def func2():
    requests.get()  # ASYNC210


async def func3():
    httpx.post()  # ASYNC210


# Negative case
async def cython_func():
    pass


# Cython: cdef class with async method
cdef class HttpClass:
    async def async_method(self):
        requests.get()  # ASYNC210
