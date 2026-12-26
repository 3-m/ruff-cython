# F707: default-except-not-last
# cython-rejects: "default 'except:' must be last"

# Baseline Python case: bare except not last
try:
    pass
except:  # F707
    pass
except ValueError:
    pass

# Negative case: bare except is last
try:
    pass
except ValueError:
    pass
except:
    pass

# cdef function case: bare except not last
cdef void test_cdef():
    try:
        pass
    except:  # F707
        pass
    except ValueError:
        pass

# cpdef function case: bare except not last
cpdef void test_cpdef():
    try:
        pass
    except:  # F707
        pass
    except ValueError:
        pass

# cdef class case: bare except not last
cdef class MyClass:
    def test_method(self):
        try:
            pass
        except:  # F707
            pass
        except ValueError:
            pass
