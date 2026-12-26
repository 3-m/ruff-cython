# Test PLR1711: Useless return

# Python function with useless return (should fire)
def python_func():
    print(5)
    return None  # PLR1711

# Python function with useless return (should fire)
def cpdef_useless():
    print(5)
    return None  # PLR1711

# Python function (should fire)
def cdef_useless():
    print(5)
    return  # PLR1711

# Python function with annotation (should fire)
def annotated_func():
    print(5)
    return None  # PLR1711

# Correct Python function with value return (should not fire)
def python_with_return():
    print(5)
    return 42

# Correct function without explicit return (should not fire)
def correct_func():
    print(5)
    # implicit return None

# Function with non-None return type (should not fire)
def func_with_value():
    return 42

# Multiple returns - not just at end (should not fire if there are other returns)
def func_multiple_returns(x):
    if x > 0:
        return x
    print(x)
    return None

# cdef function with useless return
cdef void cdef_useless_return():
    print(5)
    return  # PLR1711

# cpdef function with useless return
cpdef void cpdef_useless_return():
    print(5)
    return  # PLR1711

# cdef function returning `object` with useless return
cdef object cdef_object_useless_return():
    print(5)
    return  # PLR1711

# cdef class with useless return
cdef class CdefUselessClass:
    def method_useless_return(self):
        print(5)
        return None  # PLR1711
