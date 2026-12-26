# Python-style usage (should fire)
x = "test"
if x == "":  # PLC1901
    pass

# cdef function (should fire)
cdef void cdef_func():
    cdef str y = "value"
    if y == "":  # PLC1901
        pass

# cpdef function (should fire)
cpdef cpdef_func(str z):
    if z != "":  # PLC1901
        return True

# cdef class method (should fire)
cdef class MyClass:
    cdef str member
    def check(self):
        if self.member != "":  # PLC1901
            return True
