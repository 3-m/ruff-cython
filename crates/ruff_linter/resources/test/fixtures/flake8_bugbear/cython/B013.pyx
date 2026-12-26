# redundant-tuple-in-exception-handler

# Python: should report
def py_fn():
    try:
        x = 1
    except (ValueError,):  # B013
        pass

# Python: should NOT report
def py_fn_ok():
    try:
        x = 1
    except ValueError:
        pass


# cdef function: should report
cdef void c_fn():
    cdef int y
    try:
        y = 2
    except (TypeError,):  # B013
        pass


# cpdef function: should report
cpdef void cp_fn():
    cdef int y
    try:
        y = 2
    except (TypeError,):  # B013
        pass


# cdef function: should NOT report
cdef void c_fn_ok():
    cdef int z
    try:
        z = 3
    except TypeError:
        pass


# cdef class: should report
cdef class MyClass:
    def method(self):
        try:
            x = 1
        except (RuntimeError,):  # B013
            pass

    def method_ok(self):
        try:
            x = 1
        except RuntimeError:
            pass
