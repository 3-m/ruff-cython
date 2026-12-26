# Python-style usage (should fire)
if len([1, 2, 3]):  # PLC1802
    pass

while len("test"):  # PLC1802
    pass

# cdef function (should fire)
cdef void cdef_func():
    if len([1, 2, 3]):  # PLC1802
        pass

# cpdef function (should fire)
cpdef cpdef_func():
    if len({"a", "b"}):  # PLC1802
        pass

# cdef class method (should fire)
cdef class MyClass:
    def check(self):
        if len("string"):  # PLC1802
            return True
