# SIM107: return-in-try-except-finally
# Test in Python context
def python_func():
    try:
        x = 1 / 0
        return "1"
    except:
        return "2"
    finally:
        return "3"  # SIM107

# Test in cdef function context
cdef object cdef_func():
    try:
        x = 1 / 0
        return "1"
    except:
        return "2"
    finally:
        return "3"  # SIM107

# Test in cpdef function context
cpdef object cpdef_func():
    try:
        x = 1 / 0
        return "1"
    except:
        return "2"
    finally:
        return "3"  # SIM107

# Test in cdef class
cdef class TestClass:
    def method(self):
        try:
            x = 1 / 0
            return "1"
        except:
            return "2"
        finally:
            return "3"  # SIM107
