# C901: Complex function (McCabe complexity > 10)
# This should trigger because it has 11 decision points

def complex_function(n):  # C901
    if n > 1:
        if n > 2:
            if n > 3:
                if n > 4:
                    if n > 5:
                        if n > 6:
                            if n > 7:
                                if n > 8:
                                    if n > 9:
                                        if n > 10:
                                            return "very complex"
                                        return "complex10"
                                    return "complex9"
                                return "complex8"
                            return "complex7"
                        return "complex6"
                    return "complex5"
                return "complex4"
            return "complex3"
        return "complex2"
    return "complex1"

# Cython version in cdef function
cdef int complex_cdef(int n):  # C901
    if n > 1:
        if n > 2:
            if n > 3:
                if n > 4:
                    if n > 5:
                        if n > 6:
                            if n > 7:
                                if n > 8:
                                    if n > 9:
                                        if n > 10:
                                            return 11
                                        return 10
                                    return 9
                                return 8
                            return 7
                        return 6
                    return 5
                return 4
            return 3
        return 2
    return 1

# cpdef version (callable from Python)
cpdef int complex_cpdef(int n):  # C901
    if n > 1:
        if n > 2:
            if n > 3:
                if n > 4:
                    if n > 5:
                        if n > 6:
                            if n > 7:
                                if n > 8:
                                    if n > 9:
                                        if n > 10:
                                            return 11
                                        return 10
                                    return 9
                                return 8
                            return 7
                        return 6
                    return 5
                return 4
            return 3
        return 2
    return 1

# cdef class with complex methods
cdef class ComplexClass:
    def complex_method(self, n):  # C901
        if n > 1:
            if n > 2:
                if n > 3:
                    if n > 4:
                        if n > 5:
                            if n > 6:
                                if n > 7:
                                    if n > 8:
                                        if n > 9:
                                            if n > 10:
                                                return "very complex"
                                            return "complex10"
                                        return "complex9"
                                    return "complex8"
                                return "complex7"
                            return "complex6"
                        return "complex5"
                    return "complex4"
                return "complex3"
            return "complex2"
        return "complex1"
    
    cpdef int complex_cpdef_method(self, int n):  # C901
        if n > 1:
            if n > 2:
                if n > 3:
                    if n > 4:
                        if n > 5:
                            if n > 6:
                                if n > 7:
                                    if n > 8:
                                        if n > 9:
                                            if n > 10:
                                                return 11
                                            return 10
                                        return 9
                                    return 8
                                return 7
                            return 6
                        return 5
                    return 4
                return 3
            return 2
        return 1

# `for ... from` loops, which only Cython supports, are decision points too
cdef int complex_for_from(int n):  # C901
    cdef int i
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    return 0

# Compile-time branches contribute to complexity without evaluating conditions.
def compile_time_complexity(x):  # C901
    IF HAVE_FIRST:
        if x:
            pass
    ELIF HAVE_SECOND:
        pass
    ELIF HAVE_THIRD:
        pass
    ELIF HAVE_FOURTH:
        pass
    ELIF HAVE_FIFTH:
        pass
    ELIF HAVE_SIXTH:
        pass
    ELIF HAVE_SEVENTH:
        pass
    ELIF HAVE_EIGHTH:
        pass
    ELIF HAVE_NINTH:
        pass
    ELSE:
        pass

def compile_time_few_decisions():
    IF HAVE_FIRST:
        pass
    ELSE:
        pass
