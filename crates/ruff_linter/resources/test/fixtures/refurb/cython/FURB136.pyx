# FURB136: if-expr-min-max - Use min/max instead of if-else ternary

x = 1
y = 2

# Case 1: Ternary that should be min/max (should fire)
result1 = x if x > y else y  # FURB136

# Case 2: Another pattern (should fire)
result2 = y if x > y else x  # FURB136

# Case 3: In Cython function
cdef int choose_max(int a, int b):
    return a if a > b else b  # FURB136

# Case 4: In cpdef function with Python types
cpdef object select_min(object x, object y):
    return x if x < y else y  # FURB136

# Case 5: Not a simple min/max pattern (arithmetic in the expression)
result3 = x + y if x > y else y  # Not a min/max pattern

# Case 6: In Cython cdef class
cdef class MinMaxHelper:
    cdef int value
    def get_max(self, other):
        return self.value if self.value > other else other  # FURB136

# Case 7: Another Cython cdef class
cdef class Comparator:
    cdef public int value
    
    def max_with(self, int other):
        return self.value if self.value > other else other  # FURB136

# Case 8: More complex patterns
result5 = x if x >= y else y  # FURB136
