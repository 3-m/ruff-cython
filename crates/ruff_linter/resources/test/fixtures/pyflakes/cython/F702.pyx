# F702: continue-outside-loop
# cython-rejects: "continue statement not inside loop"

# Baseline Python case: continue outside loop
def f():
    continue  # F702

# Negative case: continue inside loop
def g():
    for i in range(3):
        continue

# cdef function case: continue outside loop
cdef void test_cdef():
    continue  # F702

# cpdef function case: continue outside loop
cpdef void test_cpdef():
    continue  # F702

# cdef class case: continue outside loop
cdef class MyClass:
    def test_method(self):
        continue  # F702
