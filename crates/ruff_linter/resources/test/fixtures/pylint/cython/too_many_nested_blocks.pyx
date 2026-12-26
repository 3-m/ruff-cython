# not-applicable(cdef, cpdef): rule scope "Checks for functions or methods with too many nested blocks"
# Deeply nested blocks - default is 5
def deeply_nested():
    if True:  # PLR1702
        if True:
            if True:
                if True:
                    if True:
                        if True:
                            pass

# Cython cpdef
cpdef deeply_nested_cpdef():
    if True:
        if True:
            if True:
                if True:
                    if True:
                        if True:
                            pass

# Cython cdef
cdef deeply_nested_cdef():
    if True:
        if True:
            if True:
                if True:
                    if True:
                        if True:
                            pass

# Cython cdef class
cdef class DeepContainer:
    def deeply_nested_method(self):
        if True:  # PLR1702
            if True:
                if True:
                    if True:
                        if True:
                            if True:
                                pass
