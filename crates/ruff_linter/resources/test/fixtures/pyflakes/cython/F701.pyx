# F701: break-outside-loop
# cython-rejects: "break statement not inside loop"

# Baseline Python case: break outside loop
def f():
    break  # F701

# Negative case: break inside loop
def g():
    for i in range(3):
        break

# cdef function case: break outside loop
cdef void test_cdef():
    break  # F701

# cpdef function case: break outside loop
cpdef void test_cpdef():
    break  # F701

# cdef class case: break outside loop
cdef class MyClass:
    def test_method(self):
        break  # F701
