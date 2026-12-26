# jump-statement-in-finally

# Python: should report
def py_fn():
    try:
        x = 1
    finally:
        return  # B012

# Python: should NOT report
def py_fn_ok():
    try:
        x = 1
    finally:
        pass


# cdef function: should report
cdef void c_fn():
    cdef int y
    try:
        y = 2
    finally:
        return  # B012


# cpdef function: should report
cpdef void cp_fn():
    cdef int y
    try:
        y = 2
    finally:
        return  # B012


# cdef function: should NOT report
cdef void c_fn_ok():
    cdef int z
    try:
        z = 3
    finally:
        pass  # OK


# cdef class: should report
cdef class MyClass:
    def method(self):
        try:
            x = 1
        finally:
            return  # B012

    def method_ok(self):
        try:
            x = 1
        finally:
            pass  # OK
