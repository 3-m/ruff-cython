@decorator
cdef   public inline unsigned long   measure(
 const unsigned char* data,
 Py_ssize_t length,
 object callback not None,
) nogil except? -1:  # header comment
 return length

@cython.cfunc
# A comment between a decorator and its Cython definition.
cdef int decorated_measure(int value):
    return value

cpdef int clamp(int value,int minimum=0,int maximum=100):
    return max(minimum,min(value,maximum))

cdef void comments(  # opening comment
    int value,
):
    # body comment
    pass

def typed(
    char* data = 0,
    object owner not None = None,
    object fallback or None = None,
    int limit: int = 10,
):
    return data
