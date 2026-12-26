# parse_options: {"mode": "cython"}
cdef:
    struct PrivFoo:
        int i
    int priv_i
    void priv_f():
        pass
cdef public:
    int pub_v
    void pub_f():
        pass
    class PubBlarg [object PubBlargObj, type PubBlargType]:
        pass
cdef api:
    void api_f():
        pass
    ctypedef public class Bar [type PyBar_Type, object PyBarObject]:
        pass
cdef public api:
    int pub_api_f(int x) except -1 nogil:
        return x
cdef nogil:
    enum Color:
        RED
