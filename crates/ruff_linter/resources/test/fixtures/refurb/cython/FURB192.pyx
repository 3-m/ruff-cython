# FURB192: sorted-min-max

# Python baseline - should fire
nums = [3, 1, 4, 1, 5]
lowest = sorted(nums)[0]  # FURB192
highest = sorted(nums)[-1]  # FURB192

# Negative case - correct usage
minimum = min(nums)
maximum = max(nums)

# cdef function
cdef int cdef_find_min():  # FURB192: cdef function
    values = [10, 5, 20]
    minimum = sorted(values)[0]  # FURB192
    return minimum

# cpdef function
cpdef int cpdef_find_max():  # FURB192: cpdef function
    items = [7, 2, 9]
    maximum = sorted(items)[-1]  # FURB192
    return maximum

# cdef class with methods
cdef class DataProcessor:  # FURB192: cdef class
    cdef list data
    
    def py_method(self):  # FURB192: method in cdef class
        return sorted(self.data)[0]  # FURB192
    
    cdef cdef_method(self):  # FURB192: cdef method
        return sorted(self.data)[-1]  # FURB192
    
    cpdef cpdef_method(self):  # FURB192: cpdef method
        return sorted(self.data)[0]  # FURB192
