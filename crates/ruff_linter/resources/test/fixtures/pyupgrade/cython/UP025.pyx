# Removing `u` changes the C string from b"a" to b"\\u0061".
def as_bytes():
    cdef const char *value = u"\u0061"
    return <bytes>value
