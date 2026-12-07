#ifndef HC_EXPORT_H
#define HC_EXPORT_H

#if defined(_WIN32)
#if defined(HC_BUILDING)
#define HC_EXPORT __declspec(dllexport)
#elif defined(HC_SHARED)
#define HC_EXPORT __declspec(dllimport)
#else
#define HC_EXPORT
#endif
#elif defined(__GNUC__)
#define HC_EXPORT __attribute__((visibility("default")))
#else
#define HC_EXPORT
#endif

#endif // HC_EXPORT_H
