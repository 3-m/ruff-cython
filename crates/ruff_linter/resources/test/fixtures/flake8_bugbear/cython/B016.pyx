# raise-literal

# Python: should report
def py_fn():
    raise False  # B016
    raise 1  # B016
    raise "error"  # B016

# Python: should NOT report
def py_fn_ok():
    raise Exception("error")
    raise ValueError()


# cdef function: should report
cdef void c_fn():
    raise False  # B016
    raise 5  # B016


# cpdef function: should report
cpdef void cp_fn():
    raise False  # B016
    raise 5  # B016


# cdef function: should NOT report
cdef void c_fn_ok():
    raise Exception("error")


# cdef class: should report
cdef class MyClass:
    def method(self):
        raise 1  # B016
        raise "error"  # B016

    def method_ok(self):
        raise RuntimeError("error")
