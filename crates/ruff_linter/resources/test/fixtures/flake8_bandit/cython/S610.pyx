# django-extra in various contexts

class Query:
    def extra(self, *args, **kwargs):
        return self

QUERY = Query()

# Python baseline
def py_fn():
    value = "unsafe"
    QUERY.extra(select={"test": value})  # S610

# cdef function
cdef void c_fn():
    value = "unsafe"
    QUERY.extra(select={"test": value})  # S610

# cpdef function
cpdef void cp_fn():
    value = "unsafe"
    QUERY.extra(select={"test": value})  # S610

# cdef class with method
cdef class MyClass:
    def method(self):
        value = "unsafe"
        QUERY.extra(select={"test": value})  # S610

# Negative
def ok_fn():
    QUERY.extra(select={"test": "safe"})
