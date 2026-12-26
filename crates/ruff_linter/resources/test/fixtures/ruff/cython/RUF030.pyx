# Okay - custom print function should not fire (moved to separate function to avoid shadowing)
def test_custom_print(s: str):
    return "Custom print"

# Module level - should fire
assert True, print("This print is not intentional.")  # RUF030

# Cython cdef function - should fire
cdef void cdef_with_assert():
    assert True, print("This should be removed.")  # RUF030

# Cython cpdef function - should fire
cpdef void cpdef_with_assert():
    assert True, print("This should be removed.")  # RUF030

# Cython class method - should fire
cdef class CythonClass:
    def method(self):
        assert True, print("Remove this print.")  # RUF030
    
    cpdef void cpdef_method(self):
        assert True, print("And this one too.")  # RUF030

# Test with renamed function so it doesn't shadow print
result = test_custom_print("test")
