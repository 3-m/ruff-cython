# F901: raise-not-implemented
# Python baseline: bad
def f():
    raise NotImplemented  # F901


# Python baseline: OK
def g():
    raise NotImplementedError


# Python baseline: negative case (not a raise statement)
def h():
    NotImplemented


# cdef function: raise NotImplemented
cdef cdef_f():
    raise NotImplemented  # F901


# cpdef function: raise NotImplemented
cpdef cpdef_f():
    raise NotImplemented  # F901


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        raise NotImplemented  # F901

    cdef cdef_method(self):
        raise NotImplemented  # F901

    cpdef cpdef_method(self):
        raise NotImplemented  # F901
