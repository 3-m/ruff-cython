# FURB105: print-empty-string - Use print() instead of print("")

# Case 1: Print empty string (should fire)
print("")  # FURB105

# Case 2: Print empty string with print() call in Cython
cdef void cython_print():
    print("")  # FURB105

# Case 3: Print in Cython cpdef function
cpdef void cpdef_print():
    print("")  # FURB105

# Case 4: Print inside nogil block (should work)
cdef nogil_example():
    with nogil:
        # nogil block can't call print directly, but for linting purpose
        pass

# Case 5: No diagnostic - non-empty string
print("hello")

# Case 6: No diagnostic - print with no args
print()

# Case 7: Empty f-string (should fire)
print(f"")  # FURB105

# Case 8: Print in Cython class method
cdef class PrintClass:
    def py_method(self):
        print("")  # FURB105
