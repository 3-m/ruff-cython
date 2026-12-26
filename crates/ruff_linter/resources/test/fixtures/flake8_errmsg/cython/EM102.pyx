# EM102: f-string in exception

# Python baseline: bad
def python_f_string():
    example = "example"
    raise RuntimeError(f"This is an {example} exception")  # EM102


# Python baseline: good (store in variable first)
def python_good():
    example = "example"
    msg = f"This is an {example} exception"
    raise RuntimeError(msg)  # silent


# Python baseline: negative (no f-string)
def negative():
    raise RuntimeError("plain string")  # EM101


# cdef function: should fire
cdef void cdef_f_string():
    cdef str example = "example"
    raise RuntimeError(f"This is an {example} exception")  # EM102


# cpdef function: should fire
cpdef void cpdef_f_string():
    cdef str example = "example"
    raise RuntimeError(f"This is an {example} exception")  # EM102


# cdef class with methods
cdef class MyClass:
    def method_def(self):
        example = "example"
        raise RuntimeError(f"This is an {example} exception")  # EM102

    cdef cdef_method(self):
        cdef str example = "example"
        raise RuntimeError(f"This is an {example} exception")  # EM102

    cpdef cpdef_method(self):
        cdef str example = "example"
        raise RuntimeError(f"This is an {example} exception")  # EM102


# `nogil` code: Cython holds the GIL while evaluating a `raise`, but not for a separate
# assignment of the message, so no fix is offered.
cdef void nogil_f_string(int index) noexcept nogil:
    raise RuntimeError(f"Bad index {index}")  # EM102


def with_nogil_f_string(int index):
    with nogil:
        raise RuntimeError(f"Bad index {index}")  # EM102
