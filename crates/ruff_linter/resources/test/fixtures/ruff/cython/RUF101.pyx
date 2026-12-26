# Python case - should fire (if PGH001 is redirected)
command = "1"
x = eval(command)  # noqa: PGH001
# ^ RUF101

# Cython function - should fire
def cython_function():
    y = eval("1 + 1")  # noqa: PGH001
    # ^ RUF101

# Inside cdef function - should fire
cpdef cython_cdef_test():
    z = eval("'x'")  # noqa: PGH001
    # ^ RUF101


cdef void cdef_test():
    a = eval("1 + 2")  # noqa: PGH001
    # ^ RUF101


cdef class CythonClass:
    def method(self):
        b = eval("2 + 2")  # noqa: PGH001
        # ^ RUF101
