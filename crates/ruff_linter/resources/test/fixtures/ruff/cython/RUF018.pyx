# RUF018: assignment-in-assert

# Python context: should trigger
def python_bad():
    x = 0
    assert (x := 0) == 0  # RUF018
    return x

# Python def function
def cython_bad():
    # Should trigger
    assert (y := 5) > 0  # RUF018
    return y

# cdef function
cdef int cdef_bad():
    assert (z := 5) > 0  # RUF018
    return z

# cpdef function
cpdef int cpdef_bad():
    assert (w := 5) > 0  # RUF018
    return w

# cdef class method
cdef class MyClass:
    def method(self):
        assert (v := 5) > 0  # RUF018
        return v

# No diagnostic: assignment not in assert
if (a := 0):  # OK
    pass

assert not (b := 1) or True  # OK - different structure

# No diagnostic: walrus in assert message
data = [1, 2, 3]
assert len(data) > 0, f"Expected data"  # OK
