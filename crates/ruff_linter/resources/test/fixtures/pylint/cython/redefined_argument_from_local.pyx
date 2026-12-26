# Test PLR1704: Redefined argument from local

# Python function with redefined parameter
def show_python(host_id=10):
    for host_id, host in [[12, "Venus"], [14, "Mars"]]:  # PLR1704
        print(host_id, host)

# Cython cpdef with redefined parameter
cpdef void show_cython(int host_id=10):
    for host_id, host in [[12, "Venus"], [14, "Mars"]]:  # PLR1704
        print(host_id, host)

# Cython cdef with redefined parameter
cdef void show_cdef(int host_id=10):
    for host_id, host in [[12, "Venus"], [14, "Mars"]]:  # PLR1704
        print(host_id, host)

# Cython with try statement redefinition
cpdef void try_redefine(str error_var):
    try:
        pass
    except ValueError as error_var:  # PLR1704
        pass

# Cython with with statement redefinition
cpdef void with_redefine(str ctx):
    with open("file.txt") as ctx:  # PLR1704
        pass

# Cython cdef class with method
cdef class DataContainer:
    def process(self, int host_id=10):
        for host_id, host in [[12, "Venus"], [14, "Mars"]]:  # PLR1704
            print(host_id, host)

# Correct usage - different variable names (should not fire)
def show_correct(host_id=10):
    for inner_host_id, host in [[12, "Venus"], [14, "Mars"]]:
        print(host_id, inner_host_id, host)

# Cdef function redefine
cdef redef_in_cdef(int param=5):
    for param, val in [[1, 2], [3, 4]]:  # PLR1704
        pass

# Cpdef function redefine
cpdef redef_in_cpdef(int param=5):
    for param, val in [[1, 2], [3, 4]]:  # PLR1704
        pass

# Cdef class redefine
cdef class RedefClass:
    def redef_method(self, int param=5):
        for param, val in [[1, 2], [3, 4]]:  # PLR1704
            pass
