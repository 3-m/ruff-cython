# Python loop variable redefinition - should fire
for i in range(10):
    i = 9  # PLW2901
    print(i)

# Nested loop with same variable - should fire
for i in range(10):
    for i in range(5):  # PLW2901
        pass
    print(i)

# With statement variable redefinition - should fire
def with_example():
    with open("file.txt") as f:
        with open("file2.txt") as f:  # PLW2901
            pass

# Cython context: Python-level for loop redefinition in def
def cython_python_level_redefinition():
    for i in range(10):
        i = 5  # PLW2901
        print(i)

# Cython: cdef function with for loop redefinition
cdef void cython_cdef_for():
    cdef int i
    for i in range(10):
        i = 0  # PLW2901
        print(i)

# Cython: cpdef function with for loop redefinition
cpdef void cython_cpdef_for():
    for i in range(10):
        i = 5  # PLW2901
        print(i)

# Cython: With statement in cdef function
cdef void cython_with_statement_cdef():
    with open("file.txt") as f:
        with open("file2.txt") as f:  # PLW2901
            pass

# Cython: cdef class method
cdef class LoopRedefiner:
    def redefine_def(self):
        for i in range(10):
            i = 5  # PLW2901
            print(i)
    
    cpdef void redefine_cpdef(self):
        for i in range(10):
            i = 0  # PLW2901
            print(i)

# Dummy variable assignment (should not fire)
def dummy_var():
    for _ in range(10):
        _ = 5  # OK - underscore is ignored
        pass
