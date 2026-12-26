# unreliable-callable-check

# Python: should report
def py_fn():
    x = object()
    if hasattr(x, "__call__"):  # B004
        pass
    if getattr(x, "__call__", False):  # B004
        pass


# Python: should NOT report
def py_fn_ok():
    x = object()
    if callable(x):
        pass


# cdef function: should report
cdef void c_fn():
    cdef object y = object()
    if hasattr(y, "__call__"):  # B004
        pass
    if getattr(y, "__call__", False):  # B004
        pass


# cpdef function: should report
cpdef void cp_fn():
    cdef object y = object()
    if hasattr(y, "__call__"):  # B004
        pass
    if getattr(y, "__call__", False):  # B004
        pass


# cdef function: should NOT report
cdef void c_fn_ok():
    cdef object z = object()
    if callable(z):
        pass


# cdef class: should report
cdef class MyClass:
    def method(self):
        x = object()
        if hasattr(x, "__call__"):  # B004
            pass
        if getattr(x, "__call__", False):  # B004
            pass

    def method_ok(self):
        x = object()
        if callable(x):
            pass
