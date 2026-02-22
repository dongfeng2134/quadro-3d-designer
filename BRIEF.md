# QUADRO 攀爬架 3D 在线设计器

## 目标
做一个类似 QUADRO 官方 3D 设计软件的网页版，用 Three.js 实现，Mac/手机都能用。

## 核心功能

### 1. 3D 编辑器
- 基于网格的 3D 编辑空间（QUADRO 管子是固定长度，自然对齐到网格）
- 点击添加管子（tube），系统自动在端点添加连接件（connector）
- 支持不同长度管子：10cm, 15cm, 20cm, 25cm, 35cm, 75cm
- 支持不同颜色：红、绿、蓝、黄（管子和连接件分别着色）
- 3D 视角：旋转、缩放、平移
- 选中零件可删除

### 2. 房间尺寸设置
- 输入房间长宽高（cm）
- 显示半透明房间边界（方便看攀爬架是否放得下）

### 3. 零件清单
- 实时显示当前使用的零件数量（各长度管子 × 数量，连接件 × 数量）
- 方便对照已有套装看够不够

### 4. QDF 文件支持
- 导入 .qdf 文件（解析后在编辑器中展示）
- 导出 .qdf 文件

### 5. 保存/加载
- 保存设计到 localStorage
- 导出/导入 JSON

## QDF 文件格式解析

QDF 是纯文本格式，核心元素：

```
material3{id, "color", type, r,g,b, ...lighting params...}
camera2{width, height, ...camera params...}
tube2{colorId, {direction_vector, position}, visibility, length, flags, ...}
connector3{type, {direction_vector, position}, visibility, flags, id1, id2, bitmask, ...}
```

### tube2 格式
`tube2{colorId, {dx, dy, dz, dw, x, y, z}, visible, length, flags, extra}`
- colorId: 对应 material3 的 id (2=red, 3=green, 4=blue, 5=yellow)
- direction: 方向向量 (dx, dy, dz, dw)，表示管子朝向
- position: (x, y, z) 管子一端的坐标（单位看起来是 0.1cm，即 200 = 20cm）
- length: 管子长度（350 = 35cm）

### connector3 格式
`connector3{type, {dx, dy, dz, dw, x, y, z}, visible, flags, id1, id2, bitmask, extra}`
- type: 连接件类型 (1=标准连接件)
- position: (x, y, z) 连接件位置

### 坐标系
- 坐标单位大约是 1 unit = 0.1cm（即 400 units = 40cm）
- Y 轴是高度（0, 400, 800, 1200 对应不同层高）
- 管子长度 350 对应 35cm 管

## 技术栈（已安装）
- React + TypeScript
- Three.js (react-three-fiber + drei)
- Vite
- Tailwind CSS v4

## 示例 QDF 文件
见 A0128.qdf（Climbing Pyramid 造型）

## 设计交互

### 添加管子流程
1. 点击连接件上的可用接口（高亮显示）
2. 弹出管子长度选择（10/15/20/25/35/75cm）
3. 选择方向（上/下/前/后/左/右）
4. 管子放置，另一端自动添加新连接件
5. 支持拖拽调整

### 删除流程
- 选中零件 → 按 Delete 或点删除按钮

### 颜色
- 左侧工具栏选择当前颜色
- 可以后续更改已放置零件的颜色

## 项目结构

```
src/
  components/
    Scene.tsx          # 3D 场景主组件
    Tube.tsx           # 管子组件
    Connector.tsx      # 连接件组件
    RoomBoundary.tsx   # 房间边界
    Toolbar.tsx        # 左侧工具栏
    PartsList.tsx      # 零件清单面板
  utils/
    qdfParser.ts       # QDF 文件解析/导出
    types.ts           # TypeScript 类型定义
  store/
    designStore.ts     # 状态管理 (zustand 或 context)
  App.tsx
  main.tsx
```
