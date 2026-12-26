# PLC0208: iteration-over-set

# Positive example from docs (should fire)
for number in {1, 2, 3}:  # PLC0208
    pass

# cdef function
cdef void test_in_cdef():
    for item in {"a", "b", "c"}:  # PLC0208
        pass

# cpdef function
cpdef test_in_cpdef():
    for x in {1, 2, 3}:  # PLC0208
        pass

# cdef class method
cdef class MyClass:
    def test_in_method(self):
        for x in {"red", "green", "blue"}:  # PLC0208
            pass

# No fire: set with non-literals
def no_fire_non_literals():
    x = 1
    for item in {x, 2, 3}:
        pass

# No fire: empty set
def no_fire_empty():
    for item in set():
        pass
