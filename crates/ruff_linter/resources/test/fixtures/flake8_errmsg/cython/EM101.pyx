# EM101: raw string in exception

# Python baseline: bad (long string)
def python_raise():
    raise RuntimeError("This is an example exception")  # EM101


# Python baseline: bad (short string)
def python_short():
    raise RuntimeError("Error")  # EM101


# Python baseline: negative (no string literal)
def negative():
    msg = "hello"
    raise RuntimeError(msg)  # silent


# cdef function: should fire
cdef void cdef_raise():
    raise RuntimeError("This is an example exception")  # EM101


# cpdef function: should fire
cpdef void cpdef_raise():
    raise RuntimeError("This is an example exception")  # EM101


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        raise RuntimeError("This is an example exception")  # EM101

    cdef cdef_method(self):
        raise RuntimeError("This is an example exception")  # EM101

    cpdef cpdef_method(self):
        raise RuntimeError("This is an example exception")  # EM101
