var __create = Object.create;
var __defProp = Object.defineProperty;
var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __getProtoOf = Object.getPrototypeOf;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __commonJS = (cb, mod) => function __require() {
  try {
    return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
  } catch (e) {
    throw mod = 0, e;
  }
};
var __copyProps = (to, from, except, desc) => {
  if (from && typeof from === "object" || typeof from === "function") {
    for (let key of __getOwnPropNames(from))
      if (!__hasOwnProp.call(to, key) && key !== except)
        __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
  }
  return to;
};
var __toESM = (mod, isNodeMode, target) => (target = mod != null ? __create(__getProtoOf(mod)) : {}, __copyProps(
  // If the importer is in node compatibility mode or this is not an ESM
  // file that has been converted to a CommonJS file using a Babel-
  // compatible transform (i.e. "__esModule" has not been set), then set
  // "default" to the CommonJS "module.exports" for node compatibility.
  isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target,
  mod
));

// node_modules/.pnpm/react@19.2.4/node_modules/react/cjs/react.production.js
var require_react_production = __commonJS({
  "node_modules/.pnpm/react@19.2.4/node_modules/react/cjs/react.production.js"(exports) {
    "use strict";
    var REACT_ELEMENT_TYPE = /* @__PURE__ */ Symbol.for("react.transitional.element");
    var REACT_PORTAL_TYPE = /* @__PURE__ */ Symbol.for("react.portal");
    var REACT_FRAGMENT_TYPE = /* @__PURE__ */ Symbol.for("react.fragment");
    var REACT_STRICT_MODE_TYPE = /* @__PURE__ */ Symbol.for("react.strict_mode");
    var REACT_PROFILER_TYPE = /* @__PURE__ */ Symbol.for("react.profiler");
    var REACT_CONSUMER_TYPE = /* @__PURE__ */ Symbol.for("react.consumer");
    var REACT_CONTEXT_TYPE = /* @__PURE__ */ Symbol.for("react.context");
    var REACT_FORWARD_REF_TYPE = /* @__PURE__ */ Symbol.for("react.forward_ref");
    var REACT_SUSPENSE_TYPE = /* @__PURE__ */ Symbol.for("react.suspense");
    var REACT_MEMO_TYPE = /* @__PURE__ */ Symbol.for("react.memo");
    var REACT_LAZY_TYPE = /* @__PURE__ */ Symbol.for("react.lazy");
    var REACT_ACTIVITY_TYPE = /* @__PURE__ */ Symbol.for("react.activity");
    var MAYBE_ITERATOR_SYMBOL = Symbol.iterator;
    function getIteratorFn(maybeIterable) {
      if (null === maybeIterable || "object" !== typeof maybeIterable) return null;
      maybeIterable = MAYBE_ITERATOR_SYMBOL && maybeIterable[MAYBE_ITERATOR_SYMBOL] || maybeIterable["@@iterator"];
      return "function" === typeof maybeIterable ? maybeIterable : null;
    }
    var ReactNoopUpdateQueue = {
      isMounted: function() {
        return false;
      },
      enqueueForceUpdate: function() {
      },
      enqueueReplaceState: function() {
      },
      enqueueSetState: function() {
      }
    };
    var assign = Object.assign;
    var emptyObject = {};
    function Component(props, context, updater) {
      this.props = props;
      this.context = context;
      this.refs = emptyObject;
      this.updater = updater || ReactNoopUpdateQueue;
    }
    Component.prototype.isReactComponent = {};
    Component.prototype.setState = function(partialState, callback) {
      if ("object" !== typeof partialState && "function" !== typeof partialState && null != partialState)
        throw Error(
          "takes an object of state variables to update or a function which returns an object of state variables."
        );
      this.updater.enqueueSetState(this, partialState, callback, "setState");
    };
    Component.prototype.forceUpdate = function(callback) {
      this.updater.enqueueForceUpdate(this, callback, "forceUpdate");
    };
    function ComponentDummy() {
    }
    ComponentDummy.prototype = Component.prototype;
    function PureComponent(props, context, updater) {
      this.props = props;
      this.context = context;
      this.refs = emptyObject;
      this.updater = updater || ReactNoopUpdateQueue;
    }
    var pureComponentPrototype = PureComponent.prototype = new ComponentDummy();
    pureComponentPrototype.constructor = PureComponent;
    assign(pureComponentPrototype, Component.prototype);
    pureComponentPrototype.isPureReactComponent = true;
    var isArrayImpl = Array.isArray;
    function noop() {
    }
    var ReactSharedInternals = { H: null, A: null, T: null, S: null };
    var hasOwnProperty = Object.prototype.hasOwnProperty;
    function ReactElement(type, key, props) {
      var refProp = props.ref;
      return {
        $$typeof: REACT_ELEMENT_TYPE,
        type,
        key,
        ref: void 0 !== refProp ? refProp : null,
        props
      };
    }
    function cloneAndReplaceKey(oldElement, newKey) {
      return ReactElement(oldElement.type, newKey, oldElement.props);
    }
    function isValidElement(object) {
      return "object" === typeof object && null !== object && object.$$typeof === REACT_ELEMENT_TYPE;
    }
    function escape(key) {
      var escaperLookup = { "=": "=0", ":": "=2" };
      return "$" + key.replace(/[=:]/g, function(match) {
        return escaperLookup[match];
      });
    }
    var userProvidedKeyEscapeRegex = /\/+/g;
    function getElementKey(element, index) {
      return "object" === typeof element && null !== element && null != element.key ? escape("" + element.key) : index.toString(36);
    }
    function resolveThenable(thenable) {
      switch (thenable.status) {
        case "fulfilled":
          return thenable.value;
        case "rejected":
          throw thenable.reason;
        default:
          switch ("string" === typeof thenable.status ? thenable.then(noop, noop) : (thenable.status = "pending", thenable.then(
            function(fulfilledValue) {
              "pending" === thenable.status && (thenable.status = "fulfilled", thenable.value = fulfilledValue);
            },
            function(error) {
              "pending" === thenable.status && (thenable.status = "rejected", thenable.reason = error);
            }
          )), thenable.status) {
            case "fulfilled":
              return thenable.value;
            case "rejected":
              throw thenable.reason;
          }
      }
      throw thenable;
    }
    function mapIntoArray(children, array, escapedPrefix, nameSoFar, callback) {
      var type = typeof children;
      if ("undefined" === type || "boolean" === type) children = null;
      var invokeCallback = false;
      if (null === children) invokeCallback = true;
      else
        switch (type) {
          case "bigint":
          case "string":
          case "number":
            invokeCallback = true;
            break;
          case "object":
            switch (children.$$typeof) {
              case REACT_ELEMENT_TYPE:
              case REACT_PORTAL_TYPE:
                invokeCallback = true;
                break;
              case REACT_LAZY_TYPE:
                return invokeCallback = children._init, mapIntoArray(
                  invokeCallback(children._payload),
                  array,
                  escapedPrefix,
                  nameSoFar,
                  callback
                );
            }
        }
      if (invokeCallback)
        return callback = callback(children), invokeCallback = "" === nameSoFar ? "." + getElementKey(children, 0) : nameSoFar, isArrayImpl(callback) ? (escapedPrefix = "", null != invokeCallback && (escapedPrefix = invokeCallback.replace(userProvidedKeyEscapeRegex, "$&/") + "/"), mapIntoArray(callback, array, escapedPrefix, "", function(c) {
          return c;
        })) : null != callback && (isValidElement(callback) && (callback = cloneAndReplaceKey(
          callback,
          escapedPrefix + (null == callback.key || children && children.key === callback.key ? "" : ("" + callback.key).replace(
            userProvidedKeyEscapeRegex,
            "$&/"
          ) + "/") + invokeCallback
        )), array.push(callback)), 1;
      invokeCallback = 0;
      var nextNamePrefix = "" === nameSoFar ? "." : nameSoFar + ":";
      if (isArrayImpl(children))
        for (var i = 0; i < children.length; i++)
          nameSoFar = children[i], type = nextNamePrefix + getElementKey(nameSoFar, i), invokeCallback += mapIntoArray(
            nameSoFar,
            array,
            escapedPrefix,
            type,
            callback
          );
      else if (i = getIteratorFn(children), "function" === typeof i)
        for (children = i.call(children), i = 0; !(nameSoFar = children.next()).done; )
          nameSoFar = nameSoFar.value, type = nextNamePrefix + getElementKey(nameSoFar, i++), invokeCallback += mapIntoArray(
            nameSoFar,
            array,
            escapedPrefix,
            type,
            callback
          );
      else if ("object" === type) {
        if ("function" === typeof children.then)
          return mapIntoArray(
            resolveThenable(children),
            array,
            escapedPrefix,
            nameSoFar,
            callback
          );
        array = String(children);
        throw Error(
          "Objects are not valid as a React child (found: " + ("[object Object]" === array ? "object with keys {" + Object.keys(children).join(", ") + "}" : array) + "). If you meant to render a collection of children, use an array instead."
        );
      }
      return invokeCallback;
    }
    function mapChildren(children, func, context) {
      if (null == children) return children;
      var result = [], count = 0;
      mapIntoArray(children, result, "", "", function(child) {
        return func.call(context, child, count++);
      });
      return result;
    }
    function lazyInitializer(payload) {
      if (-1 === payload._status) {
        var ctor = payload._result;
        ctor = ctor();
        ctor.then(
          function(moduleObject) {
            if (0 === payload._status || -1 === payload._status)
              payload._status = 1, payload._result = moduleObject;
          },
          function(error) {
            if (0 === payload._status || -1 === payload._status)
              payload._status = 2, payload._result = error;
          }
        );
        -1 === payload._status && (payload._status = 0, payload._result = ctor);
      }
      if (1 === payload._status) return payload._result.default;
      throw payload._result;
    }
    var reportGlobalError = "function" === typeof reportError ? reportError : function(error) {
      if ("object" === typeof window && "function" === typeof window.ErrorEvent) {
        var event = new window.ErrorEvent("error", {
          bubbles: true,
          cancelable: true,
          message: "object" === typeof error && null !== error && "string" === typeof error.message ? String(error.message) : String(error),
          error
        });
        if (!window.dispatchEvent(event)) return;
      } else if ("object" === typeof process && "function" === typeof process.emit) {
        process.emit("uncaughtException", error);
        return;
      }
      console.error(error);
    };
    var Children = {
      map: mapChildren,
      forEach: function(children, forEachFunc, forEachContext) {
        mapChildren(
          children,
          function() {
            forEachFunc.apply(this, arguments);
          },
          forEachContext
        );
      },
      count: function(children) {
        var n = 0;
        mapChildren(children, function() {
          n++;
        });
        return n;
      },
      toArray: function(children) {
        return mapChildren(children, function(child) {
          return child;
        }) || [];
      },
      only: function(children) {
        if (!isValidElement(children))
          throw Error(
            "React.Children.only expected to receive a single React element child."
          );
        return children;
      }
    };
    exports.Activity = REACT_ACTIVITY_TYPE;
    exports.Children = Children;
    exports.Component = Component;
    exports.Fragment = REACT_FRAGMENT_TYPE;
    exports.Profiler = REACT_PROFILER_TYPE;
    exports.PureComponent = PureComponent;
    exports.StrictMode = REACT_STRICT_MODE_TYPE;
    exports.Suspense = REACT_SUSPENSE_TYPE;
    exports.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE = ReactSharedInternals;
    exports.__COMPILER_RUNTIME = {
      __proto__: null,
      c: function(size) {
        return ReactSharedInternals.H.useMemoCache(size);
      }
    };
    exports.cache = function(fn) {
      return function() {
        return fn.apply(null, arguments);
      };
    };
    exports.cacheSignal = function() {
      return null;
    };
    exports.cloneElement = function(element, config, children) {
      if (null === element || void 0 === element)
        throw Error(
          "The argument must be a React element, but you passed " + element + "."
        );
      var props = assign({}, element.props), key = element.key;
      if (null != config)
        for (propName in void 0 !== config.key && (key = "" + config.key), config)
          !hasOwnProperty.call(config, propName) || "key" === propName || "__self" === propName || "__source" === propName || "ref" === propName && void 0 === config.ref || (props[propName] = config[propName]);
      var propName = arguments.length - 2;
      if (1 === propName) props.children = children;
      else if (1 < propName) {
        for (var childArray = Array(propName), i = 0; i < propName; i++)
          childArray[i] = arguments[i + 2];
        props.children = childArray;
      }
      return ReactElement(element.type, key, props);
    };
    exports.createContext = function(defaultValue) {
      defaultValue = {
        $$typeof: REACT_CONTEXT_TYPE,
        _currentValue: defaultValue,
        _currentValue2: defaultValue,
        _threadCount: 0,
        Provider: null,
        Consumer: null
      };
      defaultValue.Provider = defaultValue;
      defaultValue.Consumer = {
        $$typeof: REACT_CONSUMER_TYPE,
        _context: defaultValue
      };
      return defaultValue;
    };
    exports.createElement = function(type, config, children) {
      var propName, props = {}, key = null;
      if (null != config)
        for (propName in void 0 !== config.key && (key = "" + config.key), config)
          hasOwnProperty.call(config, propName) && "key" !== propName && "__self" !== propName && "__source" !== propName && (props[propName] = config[propName]);
      var childrenLength = arguments.length - 2;
      if (1 === childrenLength) props.children = children;
      else if (1 < childrenLength) {
        for (var childArray = Array(childrenLength), i = 0; i < childrenLength; i++)
          childArray[i] = arguments[i + 2];
        props.children = childArray;
      }
      if (type && type.defaultProps)
        for (propName in childrenLength = type.defaultProps, childrenLength)
          void 0 === props[propName] && (props[propName] = childrenLength[propName]);
      return ReactElement(type, key, props);
    };
    exports.createRef = function() {
      return { current: null };
    };
    exports.forwardRef = function(render) {
      return { $$typeof: REACT_FORWARD_REF_TYPE, render };
    };
    exports.isValidElement = isValidElement;
    exports.lazy = function(ctor) {
      return {
        $$typeof: REACT_LAZY_TYPE,
        _payload: { _status: -1, _result: ctor },
        _init: lazyInitializer
      };
    };
    exports.memo = function(type, compare) {
      return {
        $$typeof: REACT_MEMO_TYPE,
        type,
        compare: void 0 === compare ? null : compare
      };
    };
    exports.startTransition = function(scope) {
      var prevTransition = ReactSharedInternals.T, currentTransition = {};
      ReactSharedInternals.T = currentTransition;
      try {
        var returnValue = scope(), onStartTransitionFinish = ReactSharedInternals.S;
        null !== onStartTransitionFinish && onStartTransitionFinish(currentTransition, returnValue);
        "object" === typeof returnValue && null !== returnValue && "function" === typeof returnValue.then && returnValue.then(noop, reportGlobalError);
      } catch (error) {
        reportGlobalError(error);
      } finally {
        null !== prevTransition && null !== currentTransition.types && (prevTransition.types = currentTransition.types), ReactSharedInternals.T = prevTransition;
      }
    };
    exports.unstable_useCacheRefresh = function() {
      return ReactSharedInternals.H.useCacheRefresh();
    };
    exports.use = function(usable) {
      return ReactSharedInternals.H.use(usable);
    };
    exports.useActionState = function(action, initialState3, permalink) {
      return ReactSharedInternals.H.useActionState(action, initialState3, permalink);
    };
    exports.useCallback = function(callback, deps) {
      return ReactSharedInternals.H.useCallback(callback, deps);
    };
    exports.useContext = function(Context) {
      return ReactSharedInternals.H.useContext(Context);
    };
    exports.useDebugValue = function() {
    };
    exports.useDeferredValue = function(value, initialValue) {
      return ReactSharedInternals.H.useDeferredValue(value, initialValue);
    };
    exports.useEffect = function(create, deps) {
      return ReactSharedInternals.H.useEffect(create, deps);
    };
    exports.useEffectEvent = function(callback) {
      return ReactSharedInternals.H.useEffectEvent(callback);
    };
    exports.useId = function() {
      return ReactSharedInternals.H.useId();
    };
    exports.useImperativeHandle = function(ref, create, deps) {
      return ReactSharedInternals.H.useImperativeHandle(ref, create, deps);
    };
    exports.useInsertionEffect = function(create, deps) {
      return ReactSharedInternals.H.useInsertionEffect(create, deps);
    };
    exports.useLayoutEffect = function(create, deps) {
      return ReactSharedInternals.H.useLayoutEffect(create, deps);
    };
    exports.useMemo = function(create, deps) {
      return ReactSharedInternals.H.useMemo(create, deps);
    };
    exports.useOptimistic = function(passthrough, reducer2) {
      return ReactSharedInternals.H.useOptimistic(passthrough, reducer2);
    };
    exports.useReducer = function(reducer2, initialArg, init) {
      return ReactSharedInternals.H.useReducer(reducer2, initialArg, init);
    };
    exports.useRef = function(initialValue) {
      return ReactSharedInternals.H.useRef(initialValue);
    };
    exports.useState = function(initialState3) {
      return ReactSharedInternals.H.useState(initialState3);
    };
    exports.useSyncExternalStore = function(subscribe, getSnapshot, getServerSnapshot) {
      return ReactSharedInternals.H.useSyncExternalStore(
        subscribe,
        getSnapshot,
        getServerSnapshot
      );
    };
    exports.useTransition = function() {
      return ReactSharedInternals.H.useTransition();
    };
    exports.version = "19.2.4";
  }
});

// node_modules/.pnpm/react@19.2.4/node_modules/react/cjs/react.development.js
var require_react_development = __commonJS({
  "node_modules/.pnpm/react@19.2.4/node_modules/react/cjs/react.development.js"(exports, module) {
    "use strict";
    "production" !== process.env.NODE_ENV && (function() {
      function defineDeprecationWarning(methodName, info) {
        Object.defineProperty(Component.prototype, methodName, {
          get: function() {
            console.warn(
              "%s(...) is deprecated in plain JavaScript React classes. %s",
              info[0],
              info[1]
            );
          }
        });
      }
      function getIteratorFn(maybeIterable) {
        if (null === maybeIterable || "object" !== typeof maybeIterable)
          return null;
        maybeIterable = MAYBE_ITERATOR_SYMBOL && maybeIterable[MAYBE_ITERATOR_SYMBOL] || maybeIterable["@@iterator"];
        return "function" === typeof maybeIterable ? maybeIterable : null;
      }
      function warnNoop(publicInstance, callerName) {
        publicInstance = (publicInstance = publicInstance.constructor) && (publicInstance.displayName || publicInstance.name) || "ReactClass";
        var warningKey = publicInstance + "." + callerName;
        didWarnStateUpdateForUnmountedComponent[warningKey] || (console.error(
          "Can't call %s on a component that is not yet mounted. This is a no-op, but it might indicate a bug in your application. Instead, assign to `this.state` directly or define a `state = {};` class property with the desired state in the %s component.",
          callerName,
          publicInstance
        ), didWarnStateUpdateForUnmountedComponent[warningKey] = true);
      }
      function Component(props, context, updater) {
        this.props = props;
        this.context = context;
        this.refs = emptyObject;
        this.updater = updater || ReactNoopUpdateQueue;
      }
      function ComponentDummy() {
      }
      function PureComponent(props, context, updater) {
        this.props = props;
        this.context = context;
        this.refs = emptyObject;
        this.updater = updater || ReactNoopUpdateQueue;
      }
      function noop() {
      }
      function testStringCoercion(value) {
        return "" + value;
      }
      function checkKeyStringCoercion(value) {
        try {
          testStringCoercion(value);
          var JSCompiler_inline_result = false;
        } catch (e) {
          JSCompiler_inline_result = true;
        }
        if (JSCompiler_inline_result) {
          JSCompiler_inline_result = console;
          var JSCompiler_temp_const = JSCompiler_inline_result.error;
          var JSCompiler_inline_result$jscomp$0 = "function" === typeof Symbol && Symbol.toStringTag && value[Symbol.toStringTag] || value.constructor.name || "Object";
          JSCompiler_temp_const.call(
            JSCompiler_inline_result,
            "The provided key is an unsupported type %s. This value must be coerced to a string before using it here.",
            JSCompiler_inline_result$jscomp$0
          );
          return testStringCoercion(value);
        }
      }
      function getComponentNameFromType(type) {
        if (null == type) return null;
        if ("function" === typeof type)
          return type.$$typeof === REACT_CLIENT_REFERENCE ? null : type.displayName || type.name || null;
        if ("string" === typeof type) return type;
        switch (type) {
          case REACT_FRAGMENT_TYPE:
            return "Fragment";
          case REACT_PROFILER_TYPE:
            return "Profiler";
          case REACT_STRICT_MODE_TYPE:
            return "StrictMode";
          case REACT_SUSPENSE_TYPE:
            return "Suspense";
          case REACT_SUSPENSE_LIST_TYPE:
            return "SuspenseList";
          case REACT_ACTIVITY_TYPE:
            return "Activity";
        }
        if ("object" === typeof type)
          switch ("number" === typeof type.tag && console.error(
            "Received an unexpected object in getComponentNameFromType(). This is likely a bug in React. Please file an issue."
          ), type.$$typeof) {
            case REACT_PORTAL_TYPE:
              return "Portal";
            case REACT_CONTEXT_TYPE:
              return type.displayName || "Context";
            case REACT_CONSUMER_TYPE:
              return (type._context.displayName || "Context") + ".Consumer";
            case REACT_FORWARD_REF_TYPE:
              var innerType = type.render;
              type = type.displayName;
              type || (type = innerType.displayName || innerType.name || "", type = "" !== type ? "ForwardRef(" + type + ")" : "ForwardRef");
              return type;
            case REACT_MEMO_TYPE:
              return innerType = type.displayName || null, null !== innerType ? innerType : getComponentNameFromType(type.type) || "Memo";
            case REACT_LAZY_TYPE:
              innerType = type._payload;
              type = type._init;
              try {
                return getComponentNameFromType(type(innerType));
              } catch (x) {
              }
          }
        return null;
      }
      function getTaskName(type) {
        if (type === REACT_FRAGMENT_TYPE) return "<>";
        if ("object" === typeof type && null !== type && type.$$typeof === REACT_LAZY_TYPE)
          return "<...>";
        try {
          var name = getComponentNameFromType(type);
          return name ? "<" + name + ">" : "<...>";
        } catch (x) {
          return "<...>";
        }
      }
      function getOwner() {
        var dispatcher = ReactSharedInternals.A;
        return null === dispatcher ? null : dispatcher.getOwner();
      }
      function UnknownOwner() {
        return Error("react-stack-top-frame");
      }
      function hasValidKey(config) {
        if (hasOwnProperty.call(config, "key")) {
          var getter = Object.getOwnPropertyDescriptor(config, "key").get;
          if (getter && getter.isReactWarning) return false;
        }
        return void 0 !== config.key;
      }
      function defineKeyPropWarningGetter(props, displayName) {
        function warnAboutAccessingKey() {
          specialPropKeyWarningShown || (specialPropKeyWarningShown = true, console.error(
            "%s: `key` is not a prop. Trying to access it will result in `undefined` being returned. If you need to access the same value within the child component, you should pass it as a different prop. (https://react.dev/link/special-props)",
            displayName
          ));
        }
        warnAboutAccessingKey.isReactWarning = true;
        Object.defineProperty(props, "key", {
          get: warnAboutAccessingKey,
          configurable: true
        });
      }
      function elementRefGetterWithDeprecationWarning() {
        var componentName = getComponentNameFromType(this.type);
        didWarnAboutElementRef[componentName] || (didWarnAboutElementRef[componentName] = true, console.error(
          "Accessing element.ref was removed in React 19. ref is now a regular prop. It will be removed from the JSX Element type in a future release."
        ));
        componentName = this.props.ref;
        return void 0 !== componentName ? componentName : null;
      }
      function ReactElement(type, key, props, owner, debugStack, debugTask) {
        var refProp = props.ref;
        type = {
          $$typeof: REACT_ELEMENT_TYPE,
          type,
          key,
          props,
          _owner: owner
        };
        null !== (void 0 !== refProp ? refProp : null) ? Object.defineProperty(type, "ref", {
          enumerable: false,
          get: elementRefGetterWithDeprecationWarning
        }) : Object.defineProperty(type, "ref", { enumerable: false, value: null });
        type._store = {};
        Object.defineProperty(type._store, "validated", {
          configurable: false,
          enumerable: false,
          writable: true,
          value: 0
        });
        Object.defineProperty(type, "_debugInfo", {
          configurable: false,
          enumerable: false,
          writable: true,
          value: null
        });
        Object.defineProperty(type, "_debugStack", {
          configurable: false,
          enumerable: false,
          writable: true,
          value: debugStack
        });
        Object.defineProperty(type, "_debugTask", {
          configurable: false,
          enumerable: false,
          writable: true,
          value: debugTask
        });
        Object.freeze && (Object.freeze(type.props), Object.freeze(type));
        return type;
      }
      function cloneAndReplaceKey(oldElement, newKey) {
        newKey = ReactElement(
          oldElement.type,
          newKey,
          oldElement.props,
          oldElement._owner,
          oldElement._debugStack,
          oldElement._debugTask
        );
        oldElement._store && (newKey._store.validated = oldElement._store.validated);
        return newKey;
      }
      function validateChildKeys(node) {
        isValidElement(node) ? node._store && (node._store.validated = 1) : "object" === typeof node && null !== node && node.$$typeof === REACT_LAZY_TYPE && ("fulfilled" === node._payload.status ? isValidElement(node._payload.value) && node._payload.value._store && (node._payload.value._store.validated = 1) : node._store && (node._store.validated = 1));
      }
      function isValidElement(object) {
        return "object" === typeof object && null !== object && object.$$typeof === REACT_ELEMENT_TYPE;
      }
      function escape(key) {
        var escaperLookup = { "=": "=0", ":": "=2" };
        return "$" + key.replace(/[=:]/g, function(match) {
          return escaperLookup[match];
        });
      }
      function getElementKey(element, index) {
        return "object" === typeof element && null !== element && null != element.key ? (checkKeyStringCoercion(element.key), escape("" + element.key)) : index.toString(36);
      }
      function resolveThenable(thenable) {
        switch (thenable.status) {
          case "fulfilled":
            return thenable.value;
          case "rejected":
            throw thenable.reason;
          default:
            switch ("string" === typeof thenable.status ? thenable.then(noop, noop) : (thenable.status = "pending", thenable.then(
              function(fulfilledValue) {
                "pending" === thenable.status && (thenable.status = "fulfilled", thenable.value = fulfilledValue);
              },
              function(error) {
                "pending" === thenable.status && (thenable.status = "rejected", thenable.reason = error);
              }
            )), thenable.status) {
              case "fulfilled":
                return thenable.value;
              case "rejected":
                throw thenable.reason;
            }
        }
        throw thenable;
      }
      function mapIntoArray(children, array, escapedPrefix, nameSoFar, callback) {
        var type = typeof children;
        if ("undefined" === type || "boolean" === type) children = null;
        var invokeCallback = false;
        if (null === children) invokeCallback = true;
        else
          switch (type) {
            case "bigint":
            case "string":
            case "number":
              invokeCallback = true;
              break;
            case "object":
              switch (children.$$typeof) {
                case REACT_ELEMENT_TYPE:
                case REACT_PORTAL_TYPE:
                  invokeCallback = true;
                  break;
                case REACT_LAZY_TYPE:
                  return invokeCallback = children._init, mapIntoArray(
                    invokeCallback(children._payload),
                    array,
                    escapedPrefix,
                    nameSoFar,
                    callback
                  );
              }
          }
        if (invokeCallback) {
          invokeCallback = children;
          callback = callback(invokeCallback);
          var childKey = "" === nameSoFar ? "." + getElementKey(invokeCallback, 0) : nameSoFar;
          isArrayImpl(callback) ? (escapedPrefix = "", null != childKey && (escapedPrefix = childKey.replace(userProvidedKeyEscapeRegex, "$&/") + "/"), mapIntoArray(callback, array, escapedPrefix, "", function(c) {
            return c;
          })) : null != callback && (isValidElement(callback) && (null != callback.key && (invokeCallback && invokeCallback.key === callback.key || checkKeyStringCoercion(callback.key)), escapedPrefix = cloneAndReplaceKey(
            callback,
            escapedPrefix + (null == callback.key || invokeCallback && invokeCallback.key === callback.key ? "" : ("" + callback.key).replace(
              userProvidedKeyEscapeRegex,
              "$&/"
            ) + "/") + childKey
          ), "" !== nameSoFar && null != invokeCallback && isValidElement(invokeCallback) && null == invokeCallback.key && invokeCallback._store && !invokeCallback._store.validated && (escapedPrefix._store.validated = 2), callback = escapedPrefix), array.push(callback));
          return 1;
        }
        invokeCallback = 0;
        childKey = "" === nameSoFar ? "." : nameSoFar + ":";
        if (isArrayImpl(children))
          for (var i = 0; i < children.length; i++)
            nameSoFar = children[i], type = childKey + getElementKey(nameSoFar, i), invokeCallback += mapIntoArray(
              nameSoFar,
              array,
              escapedPrefix,
              type,
              callback
            );
        else if (i = getIteratorFn(children), "function" === typeof i)
          for (i === children.entries && (didWarnAboutMaps || console.warn(
            "Using Maps as children is not supported. Use an array of keyed ReactElements instead."
          ), didWarnAboutMaps = true), children = i.call(children), i = 0; !(nameSoFar = children.next()).done; )
            nameSoFar = nameSoFar.value, type = childKey + getElementKey(nameSoFar, i++), invokeCallback += mapIntoArray(
              nameSoFar,
              array,
              escapedPrefix,
              type,
              callback
            );
        else if ("object" === type) {
          if ("function" === typeof children.then)
            return mapIntoArray(
              resolveThenable(children),
              array,
              escapedPrefix,
              nameSoFar,
              callback
            );
          array = String(children);
          throw Error(
            "Objects are not valid as a React child (found: " + ("[object Object]" === array ? "object with keys {" + Object.keys(children).join(", ") + "}" : array) + "). If you meant to render a collection of children, use an array instead."
          );
        }
        return invokeCallback;
      }
      function mapChildren(children, func, context) {
        if (null == children) return children;
        var result = [], count = 0;
        mapIntoArray(children, result, "", "", function(child) {
          return func.call(context, child, count++);
        });
        return result;
      }
      function lazyInitializer(payload) {
        if (-1 === payload._status) {
          var ioInfo = payload._ioInfo;
          null != ioInfo && (ioInfo.start = ioInfo.end = performance.now());
          ioInfo = payload._result;
          var thenable = ioInfo();
          thenable.then(
            function(moduleObject) {
              if (0 === payload._status || -1 === payload._status) {
                payload._status = 1;
                payload._result = moduleObject;
                var _ioInfo = payload._ioInfo;
                null != _ioInfo && (_ioInfo.end = performance.now());
                void 0 === thenable.status && (thenable.status = "fulfilled", thenable.value = moduleObject);
              }
            },
            function(error) {
              if (0 === payload._status || -1 === payload._status) {
                payload._status = 2;
                payload._result = error;
                var _ioInfo2 = payload._ioInfo;
                null != _ioInfo2 && (_ioInfo2.end = performance.now());
                void 0 === thenable.status && (thenable.status = "rejected", thenable.reason = error);
              }
            }
          );
          ioInfo = payload._ioInfo;
          if (null != ioInfo) {
            ioInfo.value = thenable;
            var displayName = thenable.displayName;
            "string" === typeof displayName && (ioInfo.name = displayName);
          }
          -1 === payload._status && (payload._status = 0, payload._result = thenable);
        }
        if (1 === payload._status)
          return ioInfo = payload._result, void 0 === ioInfo && console.error(
            "lazy: Expected the result of a dynamic import() call. Instead received: %s\n\nYour code should look like: \n  const MyComponent = lazy(() => import('./MyComponent'))\n\nDid you accidentally put curly braces around the import?",
            ioInfo
          ), "default" in ioInfo || console.error(
            "lazy: Expected the result of a dynamic import() call. Instead received: %s\n\nYour code should look like: \n  const MyComponent = lazy(() => import('./MyComponent'))",
            ioInfo
          ), ioInfo.default;
        throw payload._result;
      }
      function resolveDispatcher() {
        var dispatcher = ReactSharedInternals.H;
        null === dispatcher && console.error(
          "Invalid hook call. Hooks can only be called inside of the body of a function component. This could happen for one of the following reasons:\n1. You might have mismatching versions of React and the renderer (such as React DOM)\n2. You might be breaking the Rules of Hooks\n3. You might have more than one copy of React in the same app\nSee https://react.dev/link/invalid-hook-call for tips about how to debug and fix this problem."
        );
        return dispatcher;
      }
      function releaseAsyncTransition() {
        ReactSharedInternals.asyncTransitions--;
      }
      function enqueueTask(task) {
        if (null === enqueueTaskImpl)
          try {
            var requireString = ("require" + Math.random()).slice(0, 7);
            enqueueTaskImpl = (module && module[requireString]).call(
              module,
              "timers"
            ).setImmediate;
          } catch (_err) {
            enqueueTaskImpl = function(callback) {
              false === didWarnAboutMessageChannel && (didWarnAboutMessageChannel = true, "undefined" === typeof MessageChannel && console.error(
                "This browser does not have a MessageChannel implementation, so enqueuing tasks via await act(async () => ...) will fail. Please file an issue at https://github.com/facebook/react/issues if you encounter this warning."
              ));
              var channel = new MessageChannel();
              channel.port1.onmessage = callback;
              channel.port2.postMessage(void 0);
            };
          }
        return enqueueTaskImpl(task);
      }
      function aggregateErrors(errors) {
        return 1 < errors.length && "function" === typeof AggregateError ? new AggregateError(errors) : errors[0];
      }
      function popActScope(prevActQueue, prevActScopeDepth) {
        prevActScopeDepth !== actScopeDepth - 1 && console.error(
          "You seem to have overlapping act() calls, this is not supported. Be sure to await previous act() calls before making a new one. "
        );
        actScopeDepth = prevActScopeDepth;
      }
      function recursivelyFlushAsyncActWork(returnValue, resolve, reject) {
        var queue = ReactSharedInternals.actQueue;
        if (null !== queue)
          if (0 !== queue.length)
            try {
              flushActQueue(queue);
              enqueueTask(function() {
                return recursivelyFlushAsyncActWork(returnValue, resolve, reject);
              });
              return;
            } catch (error) {
              ReactSharedInternals.thrownErrors.push(error);
            }
          else ReactSharedInternals.actQueue = null;
        0 < ReactSharedInternals.thrownErrors.length ? (queue = aggregateErrors(ReactSharedInternals.thrownErrors), ReactSharedInternals.thrownErrors.length = 0, reject(queue)) : resolve(returnValue);
      }
      function flushActQueue(queue) {
        if (!isFlushing) {
          isFlushing = true;
          var i = 0;
          try {
            for (; i < queue.length; i++) {
              var callback = queue[i];
              do {
                ReactSharedInternals.didUsePromise = false;
                var continuation = callback(false);
                if (null !== continuation) {
                  if (ReactSharedInternals.didUsePromise) {
                    queue[i] = callback;
                    queue.splice(0, i);
                    return;
                  }
                  callback = continuation;
                } else break;
              } while (1);
            }
            queue.length = 0;
          } catch (error) {
            queue.splice(0, i + 1), ReactSharedInternals.thrownErrors.push(error);
          } finally {
            isFlushing = false;
          }
        }
      }
      "undefined" !== typeof __REACT_DEVTOOLS_GLOBAL_HOOK__ && "function" === typeof __REACT_DEVTOOLS_GLOBAL_HOOK__.registerInternalModuleStart && __REACT_DEVTOOLS_GLOBAL_HOOK__.registerInternalModuleStart(Error());
      var REACT_ELEMENT_TYPE = /* @__PURE__ */ Symbol.for("react.transitional.element"), REACT_PORTAL_TYPE = /* @__PURE__ */ Symbol.for("react.portal"), REACT_FRAGMENT_TYPE = /* @__PURE__ */ Symbol.for("react.fragment"), REACT_STRICT_MODE_TYPE = /* @__PURE__ */ Symbol.for("react.strict_mode"), REACT_PROFILER_TYPE = /* @__PURE__ */ Symbol.for("react.profiler"), REACT_CONSUMER_TYPE = /* @__PURE__ */ Symbol.for("react.consumer"), REACT_CONTEXT_TYPE = /* @__PURE__ */ Symbol.for("react.context"), REACT_FORWARD_REF_TYPE = /* @__PURE__ */ Symbol.for("react.forward_ref"), REACT_SUSPENSE_TYPE = /* @__PURE__ */ Symbol.for("react.suspense"), REACT_SUSPENSE_LIST_TYPE = /* @__PURE__ */ Symbol.for("react.suspense_list"), REACT_MEMO_TYPE = /* @__PURE__ */ Symbol.for("react.memo"), REACT_LAZY_TYPE = /* @__PURE__ */ Symbol.for("react.lazy"), REACT_ACTIVITY_TYPE = /* @__PURE__ */ Symbol.for("react.activity"), MAYBE_ITERATOR_SYMBOL = Symbol.iterator, didWarnStateUpdateForUnmountedComponent = {}, ReactNoopUpdateQueue = {
        isMounted: function() {
          return false;
        },
        enqueueForceUpdate: function(publicInstance) {
          warnNoop(publicInstance, "forceUpdate");
        },
        enqueueReplaceState: function(publicInstance) {
          warnNoop(publicInstance, "replaceState");
        },
        enqueueSetState: function(publicInstance) {
          warnNoop(publicInstance, "setState");
        }
      }, assign = Object.assign, emptyObject = {};
      Object.freeze(emptyObject);
      Component.prototype.isReactComponent = {};
      Component.prototype.setState = function(partialState, callback) {
        if ("object" !== typeof partialState && "function" !== typeof partialState && null != partialState)
          throw Error(
            "takes an object of state variables to update or a function which returns an object of state variables."
          );
        this.updater.enqueueSetState(this, partialState, callback, "setState");
      };
      Component.prototype.forceUpdate = function(callback) {
        this.updater.enqueueForceUpdate(this, callback, "forceUpdate");
      };
      var deprecatedAPIs = {
        isMounted: [
          "isMounted",
          "Instead, make sure to clean up subscriptions and pending requests in componentWillUnmount to prevent memory leaks."
        ],
        replaceState: [
          "replaceState",
          "Refactor your code to use setState instead (see https://github.com/facebook/react/issues/3236)."
        ]
      };
      for (fnName in deprecatedAPIs)
        deprecatedAPIs.hasOwnProperty(fnName) && defineDeprecationWarning(fnName, deprecatedAPIs[fnName]);
      ComponentDummy.prototype = Component.prototype;
      deprecatedAPIs = PureComponent.prototype = new ComponentDummy();
      deprecatedAPIs.constructor = PureComponent;
      assign(deprecatedAPIs, Component.prototype);
      deprecatedAPIs.isPureReactComponent = true;
      var isArrayImpl = Array.isArray, REACT_CLIENT_REFERENCE = /* @__PURE__ */ Symbol.for("react.client.reference"), ReactSharedInternals = {
        H: null,
        A: null,
        T: null,
        S: null,
        actQueue: null,
        asyncTransitions: 0,
        isBatchingLegacy: false,
        didScheduleLegacyUpdate: false,
        didUsePromise: false,
        thrownErrors: [],
        getCurrentStack: null,
        recentlyCreatedOwnerStacks: 0
      }, hasOwnProperty = Object.prototype.hasOwnProperty, createTask = console.createTask ? console.createTask : function() {
        return null;
      };
      deprecatedAPIs = {
        react_stack_bottom_frame: function(callStackForError) {
          return callStackForError();
        }
      };
      var specialPropKeyWarningShown, didWarnAboutOldJSXRuntime;
      var didWarnAboutElementRef = {};
      var unknownOwnerDebugStack = deprecatedAPIs.react_stack_bottom_frame.bind(
        deprecatedAPIs,
        UnknownOwner
      )();
      var unknownOwnerDebugTask = createTask(getTaskName(UnknownOwner));
      var didWarnAboutMaps = false, userProvidedKeyEscapeRegex = /\/+/g, reportGlobalError = "function" === typeof reportError ? reportError : function(error) {
        if ("object" === typeof window && "function" === typeof window.ErrorEvent) {
          var event = new window.ErrorEvent("error", {
            bubbles: true,
            cancelable: true,
            message: "object" === typeof error && null !== error && "string" === typeof error.message ? String(error.message) : String(error),
            error
          });
          if (!window.dispatchEvent(event)) return;
        } else if ("object" === typeof process && "function" === typeof process.emit) {
          process.emit("uncaughtException", error);
          return;
        }
        console.error(error);
      }, didWarnAboutMessageChannel = false, enqueueTaskImpl = null, actScopeDepth = 0, didWarnNoAwaitAct = false, isFlushing = false, queueSeveralMicrotasks = "function" === typeof queueMicrotask ? function(callback) {
        queueMicrotask(function() {
          return queueMicrotask(callback);
        });
      } : enqueueTask;
      deprecatedAPIs = Object.freeze({
        __proto__: null,
        c: function(size) {
          return resolveDispatcher().useMemoCache(size);
        }
      });
      var fnName = {
        map: mapChildren,
        forEach: function(children, forEachFunc, forEachContext) {
          mapChildren(
            children,
            function() {
              forEachFunc.apply(this, arguments);
            },
            forEachContext
          );
        },
        count: function(children) {
          var n = 0;
          mapChildren(children, function() {
            n++;
          });
          return n;
        },
        toArray: function(children) {
          return mapChildren(children, function(child) {
            return child;
          }) || [];
        },
        only: function(children) {
          if (!isValidElement(children))
            throw Error(
              "React.Children.only expected to receive a single React element child."
            );
          return children;
        }
      };
      exports.Activity = REACT_ACTIVITY_TYPE;
      exports.Children = fnName;
      exports.Component = Component;
      exports.Fragment = REACT_FRAGMENT_TYPE;
      exports.Profiler = REACT_PROFILER_TYPE;
      exports.PureComponent = PureComponent;
      exports.StrictMode = REACT_STRICT_MODE_TYPE;
      exports.Suspense = REACT_SUSPENSE_TYPE;
      exports.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE = ReactSharedInternals;
      exports.__COMPILER_RUNTIME = deprecatedAPIs;
      exports.act = function(callback) {
        var prevActQueue = ReactSharedInternals.actQueue, prevActScopeDepth = actScopeDepth;
        actScopeDepth++;
        var queue = ReactSharedInternals.actQueue = null !== prevActQueue ? prevActQueue : [], didAwaitActCall = false;
        try {
          var result = callback();
        } catch (error) {
          ReactSharedInternals.thrownErrors.push(error);
        }
        if (0 < ReactSharedInternals.thrownErrors.length)
          throw popActScope(prevActQueue, prevActScopeDepth), callback = aggregateErrors(ReactSharedInternals.thrownErrors), ReactSharedInternals.thrownErrors.length = 0, callback;
        if (null !== result && "object" === typeof result && "function" === typeof result.then) {
          var thenable = result;
          queueSeveralMicrotasks(function() {
            didAwaitActCall || didWarnNoAwaitAct || (didWarnNoAwaitAct = true, console.error(
              "You called act(async () => ...) without await. This could lead to unexpected testing behaviour, interleaving multiple act calls and mixing their scopes. You should - await act(async () => ...);"
            ));
          });
          return {
            then: function(resolve, reject) {
              didAwaitActCall = true;
              thenable.then(
                function(returnValue) {
                  popActScope(prevActQueue, prevActScopeDepth);
                  if (0 === prevActScopeDepth) {
                    try {
                      flushActQueue(queue), enqueueTask(function() {
                        return recursivelyFlushAsyncActWork(
                          returnValue,
                          resolve,
                          reject
                        );
                      });
                    } catch (error$0) {
                      ReactSharedInternals.thrownErrors.push(error$0);
                    }
                    if (0 < ReactSharedInternals.thrownErrors.length) {
                      var _thrownError = aggregateErrors(
                        ReactSharedInternals.thrownErrors
                      );
                      ReactSharedInternals.thrownErrors.length = 0;
                      reject(_thrownError);
                    }
                  } else resolve(returnValue);
                },
                function(error) {
                  popActScope(prevActQueue, prevActScopeDepth);
                  0 < ReactSharedInternals.thrownErrors.length ? (error = aggregateErrors(
                    ReactSharedInternals.thrownErrors
                  ), ReactSharedInternals.thrownErrors.length = 0, reject(error)) : reject(error);
                }
              );
            }
          };
        }
        var returnValue$jscomp$0 = result;
        popActScope(prevActQueue, prevActScopeDepth);
        0 === prevActScopeDepth && (flushActQueue(queue), 0 !== queue.length && queueSeveralMicrotasks(function() {
          didAwaitActCall || didWarnNoAwaitAct || (didWarnNoAwaitAct = true, console.error(
            "A component suspended inside an `act` scope, but the `act` call was not awaited. When testing React components that depend on asynchronous data, you must await the result:\n\nawait act(() => ...)"
          ));
        }), ReactSharedInternals.actQueue = null);
        if (0 < ReactSharedInternals.thrownErrors.length)
          throw callback = aggregateErrors(ReactSharedInternals.thrownErrors), ReactSharedInternals.thrownErrors.length = 0, callback;
        return {
          then: function(resolve, reject) {
            didAwaitActCall = true;
            0 === prevActScopeDepth ? (ReactSharedInternals.actQueue = queue, enqueueTask(function() {
              return recursivelyFlushAsyncActWork(
                returnValue$jscomp$0,
                resolve,
                reject
              );
            })) : resolve(returnValue$jscomp$0);
          }
        };
      };
      exports.cache = function(fn) {
        return function() {
          return fn.apply(null, arguments);
        };
      };
      exports.cacheSignal = function() {
        return null;
      };
      exports.captureOwnerStack = function() {
        var getCurrentStack = ReactSharedInternals.getCurrentStack;
        return null === getCurrentStack ? null : getCurrentStack();
      };
      exports.cloneElement = function(element, config, children) {
        if (null === element || void 0 === element)
          throw Error(
            "The argument must be a React element, but you passed " + element + "."
          );
        var props = assign({}, element.props), key = element.key, owner = element._owner;
        if (null != config) {
          var JSCompiler_inline_result;
          a: {
            if (hasOwnProperty.call(config, "ref") && (JSCompiler_inline_result = Object.getOwnPropertyDescriptor(
              config,
              "ref"
            ).get) && JSCompiler_inline_result.isReactWarning) {
              JSCompiler_inline_result = false;
              break a;
            }
            JSCompiler_inline_result = void 0 !== config.ref;
          }
          JSCompiler_inline_result && (owner = getOwner());
          hasValidKey(config) && (checkKeyStringCoercion(config.key), key = "" + config.key);
          for (propName in config)
            !hasOwnProperty.call(config, propName) || "key" === propName || "__self" === propName || "__source" === propName || "ref" === propName && void 0 === config.ref || (props[propName] = config[propName]);
        }
        var propName = arguments.length - 2;
        if (1 === propName) props.children = children;
        else if (1 < propName) {
          JSCompiler_inline_result = Array(propName);
          for (var i = 0; i < propName; i++)
            JSCompiler_inline_result[i] = arguments[i + 2];
          props.children = JSCompiler_inline_result;
        }
        props = ReactElement(
          element.type,
          key,
          props,
          owner,
          element._debugStack,
          element._debugTask
        );
        for (key = 2; key < arguments.length; key++)
          validateChildKeys(arguments[key]);
        return props;
      };
      exports.createContext = function(defaultValue) {
        defaultValue = {
          $$typeof: REACT_CONTEXT_TYPE,
          _currentValue: defaultValue,
          _currentValue2: defaultValue,
          _threadCount: 0,
          Provider: null,
          Consumer: null
        };
        defaultValue.Provider = defaultValue;
        defaultValue.Consumer = {
          $$typeof: REACT_CONSUMER_TYPE,
          _context: defaultValue
        };
        defaultValue._currentRenderer = null;
        defaultValue._currentRenderer2 = null;
        return defaultValue;
      };
      exports.createElement = function(type, config, children) {
        for (var i = 2; i < arguments.length; i++)
          validateChildKeys(arguments[i]);
        i = {};
        var key = null;
        if (null != config)
          for (propName in didWarnAboutOldJSXRuntime || !("__self" in config) || "key" in config || (didWarnAboutOldJSXRuntime = true, console.warn(
            "Your app (or one of its dependencies) is using an outdated JSX transform. Update to the modern JSX transform for faster performance: https://react.dev/link/new-jsx-transform"
          )), hasValidKey(config) && (checkKeyStringCoercion(config.key), key = "" + config.key), config)
            hasOwnProperty.call(config, propName) && "key" !== propName && "__self" !== propName && "__source" !== propName && (i[propName] = config[propName]);
        var childrenLength = arguments.length - 2;
        if (1 === childrenLength) i.children = children;
        else if (1 < childrenLength) {
          for (var childArray = Array(childrenLength), _i = 0; _i < childrenLength; _i++)
            childArray[_i] = arguments[_i + 2];
          Object.freeze && Object.freeze(childArray);
          i.children = childArray;
        }
        if (type && type.defaultProps)
          for (propName in childrenLength = type.defaultProps, childrenLength)
            void 0 === i[propName] && (i[propName] = childrenLength[propName]);
        key && defineKeyPropWarningGetter(
          i,
          "function" === typeof type ? type.displayName || type.name || "Unknown" : type
        );
        var propName = 1e4 > ReactSharedInternals.recentlyCreatedOwnerStacks++;
        return ReactElement(
          type,
          key,
          i,
          getOwner(),
          propName ? Error("react-stack-top-frame") : unknownOwnerDebugStack,
          propName ? createTask(getTaskName(type)) : unknownOwnerDebugTask
        );
      };
      exports.createRef = function() {
        var refObject = { current: null };
        Object.seal(refObject);
        return refObject;
      };
      exports.forwardRef = function(render) {
        null != render && render.$$typeof === REACT_MEMO_TYPE ? console.error(
          "forwardRef requires a render function but received a `memo` component. Instead of forwardRef(memo(...)), use memo(forwardRef(...))."
        ) : "function" !== typeof render ? console.error(
          "forwardRef requires a render function but was given %s.",
          null === render ? "null" : typeof render
        ) : 0 !== render.length && 2 !== render.length && console.error(
          "forwardRef render functions accept exactly two parameters: props and ref. %s",
          1 === render.length ? "Did you forget to use the ref parameter?" : "Any additional parameter will be undefined."
        );
        null != render && null != render.defaultProps && console.error(
          "forwardRef render functions do not support defaultProps. Did you accidentally pass a React component?"
        );
        var elementType = { $$typeof: REACT_FORWARD_REF_TYPE, render }, ownName;
        Object.defineProperty(elementType, "displayName", {
          enumerable: false,
          configurable: true,
          get: function() {
            return ownName;
          },
          set: function(name) {
            ownName = name;
            render.name || render.displayName || (Object.defineProperty(render, "name", { value: name }), render.displayName = name);
          }
        });
        return elementType;
      };
      exports.isValidElement = isValidElement;
      exports.lazy = function(ctor) {
        ctor = { _status: -1, _result: ctor };
        var lazyType = {
          $$typeof: REACT_LAZY_TYPE,
          _payload: ctor,
          _init: lazyInitializer
        }, ioInfo = {
          name: "lazy",
          start: -1,
          end: -1,
          value: null,
          owner: null,
          debugStack: Error("react-stack-top-frame"),
          debugTask: console.createTask ? console.createTask("lazy()") : null
        };
        ctor._ioInfo = ioInfo;
        lazyType._debugInfo = [{ awaited: ioInfo }];
        return lazyType;
      };
      exports.memo = function(type, compare) {
        null == type && console.error(
          "memo: The first argument must be a component. Instead received: %s",
          null === type ? "null" : typeof type
        );
        compare = {
          $$typeof: REACT_MEMO_TYPE,
          type,
          compare: void 0 === compare ? null : compare
        };
        var ownName;
        Object.defineProperty(compare, "displayName", {
          enumerable: false,
          configurable: true,
          get: function() {
            return ownName;
          },
          set: function(name) {
            ownName = name;
            type.name || type.displayName || (Object.defineProperty(type, "name", { value: name }), type.displayName = name);
          }
        });
        return compare;
      };
      exports.startTransition = function(scope) {
        var prevTransition = ReactSharedInternals.T, currentTransition = {};
        currentTransition._updatedFibers = /* @__PURE__ */ new Set();
        ReactSharedInternals.T = currentTransition;
        try {
          var returnValue = scope(), onStartTransitionFinish = ReactSharedInternals.S;
          null !== onStartTransitionFinish && onStartTransitionFinish(currentTransition, returnValue);
          "object" === typeof returnValue && null !== returnValue && "function" === typeof returnValue.then && (ReactSharedInternals.asyncTransitions++, returnValue.then(releaseAsyncTransition, releaseAsyncTransition), returnValue.then(noop, reportGlobalError));
        } catch (error) {
          reportGlobalError(error);
        } finally {
          null === prevTransition && currentTransition._updatedFibers && (scope = currentTransition._updatedFibers.size, currentTransition._updatedFibers.clear(), 10 < scope && console.warn(
            "Detected a large number of updates inside startTransition. If this is due to a subscription please re-write it to use React provided hooks. Otherwise concurrent mode guarantees are off the table."
          )), null !== prevTransition && null !== currentTransition.types && (null !== prevTransition.types && prevTransition.types !== currentTransition.types && console.error(
            "We expected inner Transitions to have transferred the outer types set and that you cannot add to the outer Transition while inside the inner.This is a bug in React."
          ), prevTransition.types = currentTransition.types), ReactSharedInternals.T = prevTransition;
        }
      };
      exports.unstable_useCacheRefresh = function() {
        return resolveDispatcher().useCacheRefresh();
      };
      exports.use = function(usable) {
        return resolveDispatcher().use(usable);
      };
      exports.useActionState = function(action, initialState3, permalink) {
        return resolveDispatcher().useActionState(
          action,
          initialState3,
          permalink
        );
      };
      exports.useCallback = function(callback, deps) {
        return resolveDispatcher().useCallback(callback, deps);
      };
      exports.useContext = function(Context) {
        var dispatcher = resolveDispatcher();
        Context.$$typeof === REACT_CONSUMER_TYPE && console.error(
          "Calling useContext(Context.Consumer) is not supported and will cause bugs. Did you mean to call useContext(Context) instead?"
        );
        return dispatcher.useContext(Context);
      };
      exports.useDebugValue = function(value, formatterFn) {
        return resolveDispatcher().useDebugValue(value, formatterFn);
      };
      exports.useDeferredValue = function(value, initialValue) {
        return resolveDispatcher().useDeferredValue(value, initialValue);
      };
      exports.useEffect = function(create, deps) {
        null == create && console.warn(
          "React Hook useEffect requires an effect callback. Did you forget to pass a callback to the hook?"
        );
        return resolveDispatcher().useEffect(create, deps);
      };
      exports.useEffectEvent = function(callback) {
        return resolveDispatcher().useEffectEvent(callback);
      };
      exports.useId = function() {
        return resolveDispatcher().useId();
      };
      exports.useImperativeHandle = function(ref, create, deps) {
        return resolveDispatcher().useImperativeHandle(ref, create, deps);
      };
      exports.useInsertionEffect = function(create, deps) {
        null == create && console.warn(
          "React Hook useInsertionEffect requires an effect callback. Did you forget to pass a callback to the hook?"
        );
        return resolveDispatcher().useInsertionEffect(create, deps);
      };
      exports.useLayoutEffect = function(create, deps) {
        null == create && console.warn(
          "React Hook useLayoutEffect requires an effect callback. Did you forget to pass a callback to the hook?"
        );
        return resolveDispatcher().useLayoutEffect(create, deps);
      };
      exports.useMemo = function(create, deps) {
        return resolveDispatcher().useMemo(create, deps);
      };
      exports.useOptimistic = function(passthrough, reducer2) {
        return resolveDispatcher().useOptimistic(passthrough, reducer2);
      };
      exports.useReducer = function(reducer2, initialArg, init) {
        return resolveDispatcher().useReducer(reducer2, initialArg, init);
      };
      exports.useRef = function(initialValue) {
        return resolveDispatcher().useRef(initialValue);
      };
      exports.useState = function(initialState3) {
        return resolveDispatcher().useState(initialState3);
      };
      exports.useSyncExternalStore = function(subscribe, getSnapshot, getServerSnapshot) {
        return resolveDispatcher().useSyncExternalStore(
          subscribe,
          getSnapshot,
          getServerSnapshot
        );
      };
      exports.useTransition = function() {
        return resolveDispatcher().useTransition();
      };
      exports.version = "19.2.4";
      "undefined" !== typeof __REACT_DEVTOOLS_GLOBAL_HOOK__ && "function" === typeof __REACT_DEVTOOLS_GLOBAL_HOOK__.registerInternalModuleStop && __REACT_DEVTOOLS_GLOBAL_HOOK__.registerInternalModuleStop(Error());
    })();
  }
});

// node_modules/.pnpm/react@19.2.4/node_modules/react/index.js
var require_react = __commonJS({
  "node_modules/.pnpm/react@19.2.4/node_modules/react/index.js"(exports, module) {
    "use strict";
    if (process.env.NODE_ENV === "production") {
      module.exports = require_react_production();
    } else {
      module.exports = require_react_development();
    }
  }
});

// src/store/designStore.tsx
var import_react = __toESM(require_react(), 1);

// src/utils/types.ts
var COLOR_HEX = {
  red: "#e53e3e",
  green: "#38a169",
  blue: "#3182ce",
  yellow: "#ecc94b"
};
var CONNECTOR_SIZE = 5;
function computeTubeEndpoint(pos, dir, lengthCm) {
  const lengthUnits = lengthCm * 10;
  const mag = Math.sqrt(dir[0] ** 2 + dir[1] ** 2 + dir[2] ** 2);
  if (mag === 0) return [...pos];
  const nx = dir[0] / mag, ny = dir[1] / mag, nz = dir[2] / mag;
  return [
    pos[0] + nx * lengthUnits,
    pos[1] + ny * lengthUnits,
    pos[2] + nz * lengthUnits
  ];
}
function computeCurvedEndpoint(pos, dir, curveEnd, radiusCm) {
  const r = (radiusCm + CONNECTOR_SIZE) * 10;
  const mag = Math.sqrt(dir[0] ** 2 + dir[1] ** 2 + dir[2] ** 2);
  if (mag === 0) return [...pos];
  const nx = dir[0] / mag, ny = dir[1] / mag, nz = dir[2] / mag;
  return [
    pos[0] + r * (nx + curveEnd[0]),
    pos[1] + r * (ny + curveEnd[1]),
    pos[2] + r * (nz + curveEnd[2])
  ];
}
var DIAGONAL_STUB_FACTOR = (Math.SQRT2 - 1) / 2;
function tubeFarConnector(t) {
  if (t.curved && t.curveEnd) return computeCurvedEndpoint(t.position, t.direction, t.curveEnd, t.length);
  return computeTubeEndpoint(t.position, t.direction, t.length + CONNECTOR_SIZE);
}

// src/store/designStore.tsx
var COLORS = ["red", "green", "blue", "yellow"];
function leastUsedColor(tubes, connPos) {
  const pk2 = (p) => p.map((v) => Math.round(v)).join(",");
  const key = pk2(connPos);
  const counts = { red: 0, green: 0, blue: 0, yellow: 0 };
  for (const t of tubes) {
    const end = tubeFarConnector(t);
    if (pk2(t.position) === key || pk2(end) === key) counts[t.color]++;
  }
  const min = Math.min(...COLORS.map((c) => counts[c]));
  const candidates = COLORS.filter((c) => counts[c] === min);
  return candidates[Math.floor(Math.random() * candidates.length)];
}
function tubeEndpoints(t) {
  return [t.position, tubeFarConnector(t)];
}
var pk = (p) => p.map((v) => Math.round(v)).join(",");
function tubeOnPanelBoundary(tube, panels) {
  const [t1, t2] = tubeEndpoints(tube);
  const onEdge = (p, corners) => {
    const pr = p.map((v) => Math.round(v));
    for (let i = 0; i < 4; i++) {
      const a = corners[i].map((v) => Math.round(v));
      const b = corners[(i + 1) % 4].map((v) => Math.round(v));
      const ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
      const ap = [pr[0] - a[0], pr[1] - a[1], pr[2] - a[2]];
      const abLen = Math.sqrt(ab[0] ** 2 + ab[1] ** 2 + ab[2] ** 2);
      if (abLen === 0) continue;
      const t = (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (abLen * abLen);
      if (t < -0.01 || t > 1.01) continue;
      const proj = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
      const dist = Math.sqrt((pr[0] - proj[0]) ** 2 + (pr[1] - proj[1]) ** 2 + (pr[2] - proj[2]) ** 2);
      if (dist < 1) return true;
    }
    return false;
  };
  return panels.some((panel) => onEdge(t1, panel.corners) && onEdge(t2, panel.corners));
}
var _seq = 0;
function newConnId() {
  return `c_${Date.now()}_${_seq++}`;
}
function reconcileConnectors(existing, tubes, corners) {
  const byPos = /* @__PURE__ */ new Map();
  for (const c of existing) if (!byPos.has(pk(c.position))) byPos.set(pk(c.position), c);
  const needed = /* @__PURE__ */ new Set();
  const ensure = (p) => {
    const k = pk(p);
    needed.add(k);
    if (!byPos.has(k)) {
      byPos.set(k, { id: newConnId(), type: 1, position: [...p], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 });
    }
  };
  for (const t of tubes) {
    ensure(t.position);
    ensure(tubeFarConnector(t));
  }
  for (const c of corners) {
    ensure(c.jointPos);
    ensure(c.socketPos);
  }
  const result = [...needed].map((k) => byPos.get(k));
  if (result.length === 0) {
    return [{ id: "c_origin", type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }];
  }
  return result;
}
function findPanelCorners(tubeA, tubeB, tubes) {
  const [a1, a2] = tubeEndpoints(tubeA);
  const [b1, b2] = tubeEndpoints(tubeB);
  let shared = null;
  let aOther = null;
  let bOther = null;
  if (pk(a1) === pk(b1)) {
    shared = a1;
    aOther = a2;
    bOther = b2;
  } else if (pk(a1) === pk(b2)) {
    shared = a1;
    aOther = a2;
    bOther = b1;
  } else if (pk(a2) === pk(b1)) {
    shared = a2;
    aOther = a1;
    bOther = b2;
  } else if (pk(a2) === pk(b2)) {
    shared = a2;
    aOther = a1;
    bOther = b1;
  }
  if (!shared || !aOther || !bOther) return null;
  const dirA = [aOther[0] - shared[0], aOther[1] - shared[1], aOther[2] - shared[2]];
  const dirB = [bOther[0] - shared[0], bOther[1] - shared[1], bOther[2] - shared[2]];
  const edgeCovered = (from, to) => {
    const fx = to[0] - from[0], fy = to[1] - from[1], fz = to[2] - from[2];
    const flen = Math.hypot(fx, fy, fz);
    if (flen === 0) return true;
    const fdir = [fx / flen, fy / flen, fz / flen];
    let cur = from;
    let guard = 0;
    while (pk(cur) !== pk(to)) {
      if (guard++ > 50) return false;
      const remaining = Math.hypot(to[0] - cur[0], to[1] - cur[1], to[2] - cur[2]);
      let advanced = false;
      for (const t of tubes) {
        const [e1, e2] = tubeEndpoints(t);
        let next = null;
        if (pk(e1) === pk(cur)) next = e2;
        else if (pk(e2) === pk(cur)) next = e1;
        if (!next) continue;
        const nx = next[0] - cur[0], ny = next[1] - cur[1], nz = next[2] - cur[2];
        const nlen = Math.hypot(nx, ny, nz);
        if (nlen === 0) continue;
        const dot = nx / nlen * fdir[0] + ny / nlen * fdir[1] + nz / nlen * fdir[2];
        if (dot > 0.999 && nlen <= remaining + 1) {
          cur = next;
          advanced = true;
          break;
        }
      }
      if (!advanced) return false;
    }
    return true;
  };
  const norm = (v) => {
    const l = Math.hypot(v[0], v[1], v[2]) || 1;
    return [v[0] / l, v[1] / l, v[2] / l];
  };
  const uHat = norm(dirA);
  const vHat = norm(dirB);
  const reach = (from, dir) => {
    const pts = [from];
    let cur = from;
    let guard = 0;
    while (guard++ < 50) {
      let next = null;
      for (const t of tubes) {
        const [e1, e2] = tubeEndpoints(t);
        let cand = null;
        if (pk(e1) === pk(cur)) cand = e2;
        else if (pk(e2) === pk(cur)) cand = e1;
        if (!cand) continue;
        const d = norm([cand[0] - cur[0], cand[1] - cur[1], cand[2] - cur[2]]);
        if (d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2] > 0.999) {
          next = cand;
          break;
        }
      }
      if (!next) break;
      pts.push(next);
      cur = next;
    }
    return pts;
  };
  const aLine = reach(shared, uHat);
  const bLine = reach(shared, vHat);
  const nHat = norm([
    dirA[1] * dirB[2] - dirA[2] * dirB[1],
    dirA[2] * dirB[0] - dirA[0] * dirB[2],
    dirA[0] * dirB[1] - dirA[1] * dirB[0]
  ]);
  const hasInteriorTube = (cornerA, cornerB) => {
    const uLen = Math.hypot(cornerA[0] - shared[0], cornerA[1] - shared[1], cornerA[2] - shared[2]) || 1;
    const vLen = Math.hypot(cornerB[0] - shared[0], cornerB[1] - shared[1], cornerB[2] - shared[2]) || 1;
    const eps = 0.02;
    for (const t of tubes) {
      const [e1, e2] = tubeEndpoints(t);
      const mid = [(e1[0] + e2[0]) / 2, (e1[1] + e2[1]) / 2, (e1[2] + e2[2]) / 2];
      const rel = [mid[0] - shared[0], mid[1] - shared[1], mid[2] - shared[2]];
      const off = rel[0] * nHat[0] + rel[1] * nHat[1] + rel[2] * nHat[2];
      if (Math.abs(off) > 1) continue;
      const s = (rel[0] * uHat[0] + rel[1] * uHat[1] + rel[2] * uHat[2]) / uLen;
      const tt = (rel[0] * vHat[0] + rel[1] * vHat[1] + rel[2] * vHat[2]) / vLen;
      if (s > eps && s < 1 - eps && tt > eps && tt < 1 - eps) return true;
    }
    return false;
  };
  for (let ai = aLine.length - 1; ai >= 1; ai--) {
    for (let bj = bLine.length - 1; bj >= 1; bj--) {
      const cornerA = aLine[ai];
      const cornerB = bLine[bj];
      const far = [
        cornerA[0] + cornerB[0] - shared[0],
        cornerA[1] + cornerB[1] - shared[1],
        cornerA[2] + cornerB[2] - shared[2]
      ];
      if (!edgeCovered(cornerB, far)) continue;
      if (!edgeCovered(cornerA, far)) continue;
      if (hasInteriorTube(cornerA, cornerB)) continue;
      return [shared, cornerA, far, cornerB];
    }
  }
  return null;
}
var colorToId = { red: 2, green: 3, blue: 4, yellow: 5 };
var idSeq = Date.now();
var uid = (p) => `${p}_${idSeq++}`;
function completeDesign(value) {
  const design = value;
  return {
    tubes: design.tubes ?? [],
    connectors: design.connectors ?? [],
    panels: design.panels ?? [],
    slides: design.slides ?? [],
    corners: design.corners ?? [],
    bridges: design.bridges ?? []
  };
}
function restoreDesign(state, design) {
  const validIds = /* @__PURE__ */ new Set([
    ...design.tubes.map((item) => item.id),
    ...design.connectors.map((item) => item.id),
    ...design.panels.map((item) => item.id),
    ...design.slides.map((item) => item.id),
    ...design.corners.map((item) => item.id),
    ...design.bridges.map((item) => item.id)
  ]);
  const tubeIds = new Set(design.tubes.map((item) => item.id));
  const selectedIds = state.selectedIds.filter((id) => validIds.has(id));
  const selectedId = state.selectedId && validIds.has(state.selectedId) ? state.selectedId : selectedIds.length === 1 ? selectedIds[0] : null;
  return {
    ...state,
    design,
    selectedId,
    selectedIds,
    highlightedIds: state.highlightedIds.filter((id) => validIds.has(id)),
    panelFirstTube: state.panelFirstTube && tubeIds.has(state.panelFirstTube) ? state.panelFirstTube : null,
    slideFirstTube: state.slideFirstTube && tubeIds.has(state.slideFirstTube) ? state.slideFirstTube : null,
    bridgeFirstTube: state.bridgeFirstTube && tubeIds.has(state.bridgeFirstTube) ? state.bridgeFirstTube : null
  };
}
function reduceState(state, action) {
  switch (action.type) {
    case "SET_DESIGN": {
      return {
        ...state,
        design: completeDesign(action.design),
        selectedId: null,
        selectedIds: [],
        highlightedIds: [],
        panelFirstTube: null,
        slideFirstTube: null
      };
    }
    case "LOAD_PREVIEW": {
      return restoreDesign(state, completeDesign(action.design));
    }
    case "SET_COLOR":
      return { ...state, selectedColor: action.color };
    case "SET_LENGTH":
      return { ...state, selectedLength: action.length };
    case "TOGGLE_DIAGONAL":
      return { ...state, diagonal: !state.diagonal };
    case "TOGGLE_CURVED":
      return { ...state, curved: !state.curved };
    case "DISMISS_TOAST":
      return { ...state, toast: null };
    case "SET_TOAST":
      return { ...state, toast: action.message };
    case "SELECT": {
      const base = { ...state, panelFirstTube: null, slideFirstTube: null, bridgeFirstTube: null, diagonal: false, highlightedIds: [] };
      if (!action.id) return { ...base, selectedId: null, selectedIds: [] };
      let ids;
      if (action.additive) {
        ids = state.selectedIds.includes(action.id) ? state.selectedIds.filter((x) => x !== action.id) : [...state.selectedIds, action.id];
      } else {
        ids = [action.id];
      }
      return { ...base, selectedIds: ids, selectedId: ids.length === 1 ? ids[0] : null };
    }
    case "SELECT_MANY": {
      const base = { ...state, panelFirstTube: null, slideFirstTube: null, bridgeFirstTube: null, diagonal: false, highlightedIds: [] };
      const ids = action.additive ? [.../* @__PURE__ */ new Set([...state.selectedIds, ...action.ids])] : [...new Set(action.ids)];
      return { ...base, selectedIds: ids, selectedId: ids.length === 1 ? ids[0] : null };
    }
    case "COMMIT_DESIGN":
      return { ...state, design: action.design };
    case "SET_HIGHLIGHT": {
      const cur = [...state.highlightedIds].sort().join(",");
      const next = [...action.ids].sort().join(",");
      return { ...state, highlightedIds: cur === next && cur !== "" ? [] : action.ids };
    }
    case "DELETE_SELECTED": {
      const ids = new Set(state.selectedIds.length ? state.selectedIds : state.selectedId ? [state.selectedId] : []);
      if (ids.size === 0) return state;
      const panels = state.design.panels.filter((p) => !ids.has(p.id));
      let corners = state.design.corners.filter((cn) => !ids.has(cn.id));
      let slides = state.design.slides.filter((s) => !ids.has(s.id));
      let bridges = state.design.bridges.filter((b) => !ids.has(b.id));
      let blocked = false;
      const tubes = state.design.tubes.filter((t) => {
        if (!ids.has(t.id)) return true;
        if (tubeOnPanelBoundary(t, panels)) {
          blocked = true;
          return true;
        }
        return false;
      });
      slides = slides.filter(
        (s) => tubes.some((t) => t.id === s.topTubeId) && tubes.some((t) => t.id === s.handleTubeId)
      );
      bridges = bridges.filter(
        (b) => tubes.some((t) => t.id === b.tubeAId) && tubes.some((t) => t.id === b.tubeBId)
      );
      const tubePositions = /* @__PURE__ */ new Set();
      for (const t of tubes) {
        tubePositions.add(pk(t.position));
        tubePositions.add(pk(tubeFarConnector(t)));
      }
      corners = corners.filter((cn) => tubePositions.has(pk(cn.jointPos)));
      const keep = new Set(tubePositions);
      for (const cn of corners) {
        keep.add(pk(cn.jointPos));
        keep.add(pk(cn.socketPos));
      }
      let connectors = state.design.connectors.filter((c) => keep.has(pk(c.position)));
      if (tubes.length === 0 && connectors.length === 0) {
        connectors = [{ id: "c_origin", type: 1, position: [0, 0, 0], direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }];
      }
      return {
        ...state,
        design: { tubes, connectors, panels, slides, corners, bridges },
        selectedId: null,
        selectedIds: [],
        toast: blocked ? "toast.panelBoundary" : state.toast
      };
    }
    case "ADD_TUBE": {
      const conn = state.design.connectors.find((c) => c.id === action.connectorId);
      if (!conn) return state;
      const dir = [action.direction[0] * 4, action.direction[1] * 4, action.direction[2] * 4, 0];
      const lengthCm = state.selectedLength;
      const color = state.selectedColor === "random" ? leastUsedColor(state.design.tubes, conn.position) : state.selectedColor;
      const isCurved = !!action.curveEnd;
      const newTube = {
        id: uid("t"),
        colorId: colorToId[color],
        color,
        position: [...conn.position],
        direction: dir,
        length: lengthCm,
        visible: true,
        ...isCurved ? { curved: true, curveEnd: action.curveEnd } : {}
      };
      const endpoint = isCurved ? computeCurvedEndpoint(conn.position, dir, action.curveEnd, lengthCm) : computeTubeEndpoint(conn.position, dir, lengthCm + CONNECTOR_SIZE);
      const pk2 = (p) => p.map((v) => Math.round(v)).join(",");
      const existing = state.design.connectors.find((c) => pk2(c.position) === pk2(endpoint));
      const newConnectors = existing ? state.design.connectors : [...state.design.connectors, {
        id: uid("c"),
        type: 1,
        position: endpoint,
        direction: [4, 0, 0, 0],
        visible: true,
        bitmask: 4095,
        id1: 0,
        id2: 0
      }];
      return {
        ...state,
        design: {
          ...state.design,
          tubes: [...state.design.tubes, newTube],
          connectors: newConnectors
        }
      };
    }
    case "ADD_CORNER": {
      const conn = state.design.connectors.find((c) => c.id === action.connectorId);
      if (!conn) return state;
      const pk2 = (p) => p.map((v) => Math.round(v)).join(",");
      if (state.design.corners.some((cn) => pk2(cn.jointPos) === pk2(conn.position))) return state;
      const d = action.direction;
      const mag = Math.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2) || 1;
      const dir = [d[0] / mag, d[1] / mag, d[2] / mag];
      const s = DIAGONAL_STUB_FACTOR * (state.selectedLength + CONNECTOR_SIZE) * 10;
      const socket = [
        conn.position[0] + dir[0] * s,
        conn.position[1] + dir[1] * s,
        conn.position[2] + dir[2] * s
      ];
      const corner = { id: uid("k"), jointPos: [...conn.position], socketPos: socket, dir };
      const socketExists = state.design.connectors.some((c) => pk2(c.position) === pk2(socket));
      const newConnectors = socketExists ? state.design.connectors : [...state.design.connectors, {
        id: uid("c"),
        type: 1,
        position: socket,
        direction: [4, 0, 0, 0],
        visible: true,
        bitmask: 4095,
        id1: 0,
        id2: 0
      }];
      return {
        ...state,
        diagonal: false,
        // one-shot: clear the 45° mode after placing a corner
        design: {
          ...state.design,
          corners: [...state.design.corners, corner],
          connectors: newConnectors
        }
      };
    }
    case "FLIP_CORNER": {
      const corner = state.design.corners.find((cn) => cn.id === action.cornerId);
      if (!corner) return state;
      const d = corner.dir;
      const flipped = !!corner.flip;
      const tube = flipped ? state.design.tubes.find((t) => pk(tubeFarConnector(t)) === pk(corner.jointPos)) : state.design.tubes.find((t) => pk(t.position) === pk(corner.socketPos));
      if (!tube) {
        return { ...state, toast: "toast.attachTubeFirst" };
      }
      const stub = Math.hypot(
        corner.socketPos[0] - corner.jointPos[0],
        corner.socketPos[1] - corner.jointPos[1],
        corner.socketPos[2] - corner.jointPos[2]
      );
      const Lspan = (tube.length + CONNECTOR_SIZE) * 10;
      const add = (p, k) => [p[0] + d[0] * k, p[1] + d[1] * k, p[2] + d[2] * k];
      let newTube;
      let newCorner;
      if (!flipped) {
        const P = corner.jointPos;
        const F = tubeFarConnector(tube);
        const Sprime = add(P, Lspan);
        newTube = { ...tube, position: [...P] };
        newCorner = { ...corner, flip: true, jointPos: Sprime, socketPos: F };
      } else {
        const P = [...tube.position];
        const S = add(P, stub);
        newTube = { ...tube, position: S };
        newCorner = { ...corner, flip: false, jointPos: P, socketPos: S };
      }
      const tubes = state.design.tubes.map((t) => t.id === tube.id ? newTube : t);
      const corners = state.design.corners.map((cn) => cn.id === corner.id ? newCorner : cn);
      const connectors = reconcileConnectors(state.design.connectors, tubes, corners);
      return { ...state, design: { ...state.design, tubes, corners, connectors } };
    }
    case "ADD_PANEL": {
      if (!state.panelFirstTube) {
        return { ...state, panelFirstTube: action.tubeId };
      }
      const tubeA = state.design.tubes.find((t) => t.id === state.panelFirstTube);
      const tubeB = state.design.tubes.find((t) => t.id === action.tubeId);
      if (!tubeA || !tubeB || tubeA.id === tubeB.id) {
        return { ...state, panelFirstTube: null };
      }
      const corners = findPanelCorners(tubeA, tubeB, state.design.tubes);
      if (!corners) return { ...state, panelFirstTube: null };
      const cornerKey = corners.map((c) => c.map((v) => Math.round(v)).join(",")).sort().join("|");
      const duplicate = state.design.panels.some(
        (p) => p.corners.map((c) => c.map((v) => Math.round(v)).join(",")).sort().join("|") === cornerKey
      );
      if (duplicate) return { ...state, panelFirstTube: null };
      const panelColor = state.selectedColor === "random" ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]] : COLOR_HEX[state.selectedColor];
      const panel = {
        id: uid("p"),
        corners,
        color: panelColor
      };
      return {
        ...state,
        design: { ...state.design, panels: [...state.design.panels, panel] },
        panelFirstTube: null
      };
    }
    case "DELETE_PANEL":
      return {
        ...state,
        design: { ...state.design, panels: state.design.panels.filter((p) => p.id !== action.panelId) }
      };
    case "ROTATE_CURVE": {
      const tube = state.design.tubes.find((t) => t.id === action.tubeId);
      if (!tube || !tube.curved || !tube.curveEnd) return state;
      const d = tube.direction;
      const mag = Math.sqrt(d[0] ** 2 + d[1] ** 2 + d[2] ** 2);
      const axis = [d[0] / mag, d[1] / mag, d[2] / mag];
      const ce = tube.curveEnd;
      const angle = action.direction * Math.PI / 2;
      const cos = Math.round(Math.cos(angle));
      const sin = Math.round(Math.sin(angle));
      const cx = axis[1] * ce[2] - axis[2] * ce[1];
      const cy = axis[2] * ce[0] - axis[0] * ce[2];
      const cz = axis[0] * ce[1] - axis[1] * ce[0];
      const dot = axis[0] * ce[0] + axis[1] * ce[1] + axis[2] * ce[2];
      const newCE = [
        Math.round(ce[0] * cos + cx * sin + axis[0] * dot * (1 - cos)),
        Math.round(ce[1] * cos + cy * sin + axis[1] * dot * (1 - cos)),
        Math.round(ce[2] * cos + cz * sin + axis[2] * dot * (1 - cos))
      ];
      const oldEnd = computeCurvedEndpoint(tube.position, tube.direction, tube.curveEnd, tube.length);
      const newEnd = computeCurvedEndpoint(tube.position, tube.direction, newCE, tube.length);
      const updatedTube = { ...tube, curveEnd: newCE };
      const newTubes = state.design.tubes.map((t) => t.id === tube.id ? updatedTube : t);
      const oldKey = oldEnd.map((v) => Math.round(v)).join(",");
      const newKey = newEnd.map((v) => Math.round(v)).join(",");
      let conns = state.design.connectors;
      if (oldKey !== newKey) {
        const oldStillUsed = newTubes.some((t) => {
          const [e1, e2] = tubeEndpoints(t);
          return pk(e1) === oldKey || pk(e2) === oldKey;
        });
        if (!oldStillUsed) conns = conns.filter((c) => pk(c.position) !== oldKey);
        if (!conns.some((c) => pk(c.position) === newKey)) {
          conns = [...conns, { id: uid("c"), type: 1, position: newEnd, direction: [4, 0, 0, 0], visible: true, bitmask: 4095, id1: 0, id2: 0 }];
        }
      }
      return { ...state, design: { ...state.design, tubes: newTubes, connectors: conns } };
    }
    case "EDIT_TUBE_COLOR": {
      const colorId = colorToId[action.color];
      return {
        ...state,
        design: {
          ...state.design,
          tubes: state.design.tubes.map(
            (t) => t.id === action.tubeId ? { ...t, color: action.color, colorId } : t
          )
        }
      };
    }
    case "EDIT_PANEL_COLOR":
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(
            (p) => p.id === action.panelId ? { ...p, color: action.color } : p
          )
        }
      };
    case "FLIP_PANEL":
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(
            (p) => p.id === action.panelId ? { ...p, normalFlip: !p.normalFlip } : p
          )
        }
      };
    case "SET_PANEL_MATERIAL":
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(
            (p) => p.id === action.panelId ? { ...p, material: action.material } : p
          )
        }
      };
    case "TOGGLE_RAINBOW_DIR":
      return {
        ...state,
        design: {
          ...state.design,
          panels: state.design.panels.map(
            (p) => p.id === action.panelId ? { ...p, rainbowVertical: !p.rainbowVertical } : p
          )
        }
      };
    case "ADD_SLIDE": {
      if (!state.slideFirstTube) {
        return { ...state, slideFirstTube: action.tubeId };
      }
      const topTube = state.design.tubes.find((t) => t.id === state.slideFirstTube);
      const handleTube = state.design.tubes.find((t) => t.id === action.tubeId);
      if (!topTube || !handleTube || topTube.id === handleTube.id) {
        return { ...state, slideFirstTube: null };
      }
      const tDir = topTube.direction;
      const isHoriz = Math.abs(tDir[1]) < 0.01;
      const hDir = handleTube.direction;
      const isVert = Math.abs(hDir[0]) < 0.01 && Math.abs(hDir[2]) < 0.01 && Math.abs(hDir[1]) > 0.01;
      if (!isHoriz || !isVert) return { ...state, slideFirstTube: null };
      const color = state.selectedColor === "random" ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]] : COLOR_HEX[state.selectedColor];
      const slide = { id: uid("sl"), topTubeId: topTube.id, handleTubeId: handleTube.id, color };
      return {
        ...state,
        slideFirstTube: null,
        design: { ...state.design, slides: [...state.design.slides, slide] }
      };
    }
    case "FLIP_SLIDE":
      return {
        ...state,
        design: {
          ...state.design,
          slides: state.design.slides.map(
            (s) => s.id === action.slideId ? { ...s, flip: !s.flip } : s
          )
        }
      };
    case "EDIT_SLIDE_COLOR":
      return {
        ...state,
        design: {
          ...state.design,
          slides: state.design.slides.map(
            (s) => s.id === action.slideId ? { ...s, color: action.color } : s
          )
        }
      };
    case "ADD_BRIDGE": {
      if (!state.bridgeFirstTube) {
        return { ...state, bridgeFirstTube: action.tubeId };
      }
      const tubeA = state.design.tubes.find((t) => t.id === state.bridgeFirstTube);
      const tubeB = state.design.tubes.find((t) => t.id === action.tubeId);
      if (!tubeA || !tubeB || tubeA.id === tubeB.id) {
        return { ...state, bridgeFirstTube: null };
      }
      const norm = (d) => {
        const m = Math.hypot(d[0], d[1], d[2]) || 1;
        return [d[0] / m, d[1] / m, d[2] / m];
      };
      const na = norm(tubeA.direction), nb = norm(tubeB.direction);
      const dot = Math.abs(na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]);
      if (dot < 0.99) return { ...state, bridgeFirstTube: null, toast: "Bridge needs two parallel tubes." };
      const color = state.selectedColor === "random" ? COLOR_HEX[COLORS[Math.floor(Math.random() * COLORS.length)]] : COLOR_HEX[state.selectedColor];
      const bridge = { id: uid("br"), tubeAId: tubeA.id, tubeBId: tubeB.id, color };
      return {
        ...state,
        bridgeFirstTube: null,
        design: { ...state.design, bridges: [...state.design.bridges, bridge] }
      };
    }
    case "EDIT_BRIDGE_COLOR":
      return {
        ...state,
        design: {
          ...state.design,
          bridges: state.design.bridges.map(
            (b) => b.id === action.bridgeId ? { ...b, color: action.color } : b
          )
        }
      };
    case "CLEAR":
      return { ...initialState };
    default:
      return state;
  }
}
var HISTORY_LIMIT = 50;
function reducer(state, action) {
  if (action.type === "UNDO") {
    if (state.past.length === 0) return state;
    const previous = state.past[state.past.length - 1];
    return restoreDesign({
      ...state,
      past: state.past.slice(0, -1),
      future: [state.design, ...state.future].slice(0, HISTORY_LIMIT)
    }, previous);
  }
  if (action.type === "REDO") {
    if (state.future.length === 0) return state;
    const next2 = state.future[0];
    return restoreDesign({
      ...state,
      past: [...state.past, state.design].slice(-HISTORY_LIMIT),
      future: state.future.slice(1)
    }, next2);
  }
  const next = reduceState(state, action);
  if (action.type === "SET_DESIGN" || action.type === "LOAD_PREVIEW") {
    return { ...next, past: [], future: [] };
  }
  if (next.design === state.design) return next;
  return {
    ...next,
    past: [...state.past, state.design].slice(-HISTORY_LIMIT),
    future: []
  };
}
var initialState = {
  design: {
    tubes: [],
    connectors: [{
      id: "c_origin",
      type: 1,
      position: [0, 0, 0],
      direction: [4, 0, 0, 0],
      visible: true,
      bitmask: 4095,
      id1: 0,
      id2: 0
    }],
    panels: [],
    slides: [],
    corners: [],
    bridges: []
  },
  past: [],
  future: [],
  selectedColor: "random",
  selectedLength: 35,
  selectedId: null,
  selectedIds: [],
  highlightedIds: [],
  panelFirstTube: null,
  slideFirstTube: null,
  bridgeFirstTube: null,
  diagonal: false,
  curved: false,
  toast: null
};
function initialDesignState() {
  return structuredClone(initialState);
}
function resetDesignIdSequence(idSeed) {
  idSeq = idSeed;
  _seq = 0;
}
function reduceDesignState(state, action) {
  return reducer(state, action);
}
var Ctx = (0, import_react.createContext)({ state: initialState, dispatch: () => {
}, preview: false });

// migration/domainAdapter.ts
function initialState2() {
  return initialDesignState();
}
function reduceDesignStateJson(state, action, idSeed) {
  resetDesignIdSequence(idSeed);
  return reduceDesignState(
    state,
    action
  );
}
export {
  initialState2 as initialState,
  reduceDesignStateJson
};
/*! Bundled license information:

react/cjs/react.production.js:
  (**
   * @license React
   * react.production.js
   *
   * Copyright (c) Meta Platforms, Inc. and affiliates.
   *
   * This source code is licensed under the MIT license found in the
   * LICENSE file in the root directory of this source tree.
   *)

react/cjs/react.development.js:
  (**
   * @license React
   * react.development.js
   *
   * Copyright (c) Meta Platforms, Inc. and affiliates.
   *
   * This source code is licensed under the MIT license found in the
   * LICENSE file in the root directory of this source tree.
   *)
*/
