# Python baseline cases - ISC001
python_single = "one" "two"  # ISC001
python_explicit = "one" + "two"  # negative
python_collection = ["one" "two"]  # ISC001, ISC004

# Python baseline cases - ISC002
# v ISC002
python_multi = "one" \
    "two"

# cdef function - ISC001
cdef object cdef_single():
    single = "one" "two"  # ISC001
    return single

# cdef function - ISC002
cdef object cdef_multi():
    # v ISC002
    multi = "one" \
        "two"
    return multi

# cpdef function - ISC001
cpdef object cpdef_single():
    single = "one" "two"  # ISC001
    return single

# cpdef function - ISC002
cpdef object cpdef_multi():
    # v ISC002
    multi = "one" \
        "two"
    return multi

# cdef class with implicit string concatenation
cdef class MyClass:
    cdef str cdef_field
    
    def __init__(self):
        self.cdef_field = "one" "two"  # ISC001
    
    cpdef object cpdef_method(self):
        cpdef_result = "one" "two"  # ISC001
        return cpdef_result
    
    def def_method(self):
        def_result = "one" "two"  # ISC001
        return def_result
    
    cdef object cdef_method(self):
        cdef_result = "one" "two"  # ISC001
        return cdef_result
    
    cdef object cdef_method_multi(self):
        # v ISC002
        cdef_multi = "one" \
            "two"
        return cdef_multi

# Negative case: explicit concatenation should not be reported
negative = "one" + "two"
