# EM103: .format() call in exception

# Python baseline: bad
def python_format():
    example = "example"
    raise RuntimeError("This is an {example} exception".format(example=example))  # EM103


# Python baseline: good (store in variable first)
def python_good():
    example = "example"
    msg = "This is an {example} exception".format(example=example)
    raise RuntimeError(msg)  # silent


# Python baseline: negative (no .format() call)
def negative():
    raise RuntimeError("plain string")  # EM101


# cdef function: should fire
cdef void cdef_format():
    cdef str example = "example"
    raise RuntimeError("This is an {example} exception".format(example=example))  # EM103


# cpdef function: should fire
cpdef void cpdef_format():
    cdef str example = "example"
    raise RuntimeError("This is an {example} exception".format(example=example))  # EM103


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        example = "example"
        raise RuntimeError("This is an {example} exception".format(example=example))  # EM103

    cdef cdef_method(self):
        cdef str example = "example"
        raise RuntimeError("This is an {example} exception".format(example=example))  # EM103

    cpdef cpdef_method(self):
        cdef str example = "example"
        raise RuntimeError("This is an {example} exception".format(example=example))  # EM103
