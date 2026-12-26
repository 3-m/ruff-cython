import httpx

# not-applicable(cdef): cython error "Syntax error in C variable declaration"
# not-applicable(cpdef): cython error "Syntax error in C variable declaration"

async def async_func():
    client = httpx.Client()
    response = client.get("https://example.com")  # ASYNC212
    return response

# Negative case
def regular_func():
    client = httpx.Client()
    response = client.get("https://example.com")
    return response


# Cython: cdef class with async method
cdef class HttpxClass:
    async def async_method(self):
        client = httpx.Client()
        response = client.get("https://example.com")  # ASYNC212
        return response
