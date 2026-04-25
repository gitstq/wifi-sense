# WiFi Sense - 自研WiFi人体感知系统

## 🎉 项目介绍

WiFi Sense是一个基于WiFi信号的人体感知系统，能够通过分析WiFi信道状态信息（CSI）实现实时人体姿态估计、生命体征监测和存在检测，无需摄像头，保护用户隐私。

### 核心价值
- **隐私保护**：不使用摄像头，完全基于WiFi信号
- **全天候监测**：不受光照条件限制，可在黑暗环境中工作
- **低成本部署**：利用现有WiFi网络，无需额外硬件
- **多场景适用**：可应用于智能家居、医疗健康、安防监控等领域

### 自研差异化亮点
- **高性能信号处理**：基于Rust语言实现，处理速度快，内存占用低
- **多节点协同**：支持多个ESP32节点同时工作，提高覆盖范围和准确性
- **轻量级AI模型**：针对边缘设备优化，无需强大的计算资源
- **完整的API服务**：提供RESTful API和WebSocket实时数据推送
- **模块化设计**：易于扩展和定制，支持不同硬件平台

### 灵感来源
本项目受到GitHub上RuView项目的启发，参考了其产品逻辑和解决的痛点，但进行了独立自研开发，实现了差异化优化。

## ✨ 核心特性

### 1. WiFi信号采集与处理
- 支持ESP32-S3硬件采集CSI数据
- 支持从现有WiFi路由器获取RSSI数据
- 信号预处理、滤波和特征提取

### 2. 人体姿态估计
- 实时17关键点人体姿态估计
- 多人体追踪（支持最多10人）
- 姿态识别和动作分类

### 3. 生命体征监测
- 呼吸率检测
- 心率监测
- 睡眠质量分析

### 4. 存在检测
- 房间占用检测
- 人员计数
- 活动区域分析

### 5. 多节点融合
- 支持多个ESP32节点协同工作
- 信号融合算法提高准确性
- 覆盖更大区域

### 6. 系统服务
- RESTful API接口
- WebSocket实时数据推送
- 配置管理和设备管理

## 🚀 快速开始

### 环境要求
- Rust 1.70+
- Node.js 18+（前端）
- ESP-IDF 5.4+（ESP32开发）

### 安装步骤

1. **克隆仓库**
```bash
git clone https://github.com/gitstq/wifi-sense.git
cd wifi-sense
```

2. **安装依赖**
```bash
# 安装Rust依赖
cargo build

# 安装前端依赖（可选）
cd wifi-sense-ui
npm install
```

3. **配置ESP32**
- 参考 `wifi-sense-esp32` 目录下的说明文档
- 烧录固件到ESP32-S3设备

4. **启动服务**
```bash
cargo run
```

### 本地开发命令
- **运行服务**：`cargo run`
- **编译项目**：`cargo build`
- **运行测试**：`cargo test`

## 📖 详细使用指南

### API接口

#### 健康检查
```bash
GET /health
```

#### 处理WiFi信号
```bash
POST /api/signal
Content-Type: application/json

{
  "timestamp": 1620000000,
  "rssi": -65,
  "csi_data": [1, 2, 3, 4, 5]
}
```

#### 获取特征
```bash
GET /api/features
```

#### 姿态估计
```bash
GET /api/pose
```

#### 生命体征监测
```bash
GET /api/vital-signs
```

#### 存在检测
```bash
GET /api/presence
```

### 典型使用场景

#### 智能家居
- 自动调节灯光和空调
- 检测老人跌倒
- 监控家庭安全

#### 医疗健康
- 远程监测患者生命体征
- 睡眠质量分析
- 康复训练监测

#### 安防监控
- 房间占用检测
- 异常行为识别
- 人员计数

## 💡 设计思路与迭代规划

### 设计理念
- **隐私优先**：不使用摄像头，保护用户隐私
- **模块化设计**：便于扩展和定制
- **跨平台兼容**：支持不同硬件和操作系统
- **实时性能**：低延迟，实时响应

### 技术选型原因
- **Rust**：高性能、内存安全、跨平台
- **Axum**：轻量级、高性能的Web框架
- **SQLite**：轻量级嵌入式数据库
- **ESP32-S3**：低功耗、WiFi支持、易于开发

### 后续功能迭代计划
1. **v1.0.0**：基础功能实现
2. **v1.1.0**：多节点支持和信号融合
3. **v1.2.0**：高级姿态识别和动作分类
4. **v1.3.0**：云服务集成
5. **v2.0.0**：边缘AI模型优化

### 社区贡献方向
- 硬件支持扩展
- 算法优化
- 前端界面改进
- 文档完善

## 📦 打包与部署指南

### 本地部署
1. 安装依赖
2. 编译项目
3. 配置硬件（ESP32-S3）
4. 启动服务

### Docker部署
```bash
docker build -t wifi-sense .
docker run -p 8000:8000 wifi-sense
```

### 跨平台编译
```bash
# Windows
target=x86_64-pc-windows-msvc cargo build --release

# macOS
target=x86_64-apple-darwin cargo build --release

# Linux
target=x86_64-unknown-linux-gnu cargo build --release
```

## 🤝 贡献指南

### PR提交规范
- 遵循Angular提交规范
- 提交前运行测试
- 提供详细的PR描述

### Issue反馈规则
- 清晰描述问题
- 提供复现步骤
- 包含系统环境信息

## 📄 开源协议说明

本项目采用MIT开源协议，详见[LICENSE](LICENSE)文件。

---

# WiFi Sense - 自研WiFi人體感知系統

## 🎉 專案介紹

WiFi Sense是一個基於WiFi信號的人體感知系統，能夠通過分析WiFi信道狀態資訊（CSI）實現實時人體姿態估計、生命體徵監測和存在檢測，無需攝像頭，保護用戶隱私。

### 核心價值
- **隱私保護**：不使用攝像頭，完全基於WiFi信號
- **全天候監測**：不受光照條件限制，可在黑暗環境中工作
- **低成本部署**：利用現有WiFi網絡，無需額外硬件
- **多場景適用**：可應用於智能家居、醫療健康、安防監控等領域

### 自研差異化亮點
- **高性能信號處理**：基於Rust語言實現，處理速度快，內存佔用低
- **多節點協同**：支持多個ESP32節點同時工作，提高覆蓋範圍和準確性
- **輕量級AI模型**：針對邊緣設備優化，無需強大的計算資源
- **完整的API服務**：提供RESTful API和WebSocket實時數據推送
- **模組化設計**：易於擴展和定制，支持不同硬件平台

### 靈感來源
本專案受到GitHub上RuView專案的啟發，參考了其產品邏輯和解決的痛點，但進行了獨立自研開發，實現了差異化優化。

## ✨ 核心特性

### 1. WiFi信號採集與處理
- 支持ESP32-S3硬件採集CSI數據
- 支持從現有WiFi路由器獲取RSSI數據
- 信號預處理、濾波和特徵提取

### 2. 人體姿態估計
- 實時17關鍵點人體姿態估計
- 多人體追蹤（支持最多10人）
- 姿態識別和動作分類

### 3. 生命體徵監測
- 呼吸率檢測
- 心率監測
- 睡眠質量分析

### 4. 存在檢測
- 房間佔用檢測
- 人員計數
- 活動區域分析

### 5. 多節點融合
- 支持多個ESP32節點協同工作
- 信號融合算法提高準確性
- 覆蓋更大區域

### 6. 系統服務
- RESTful API接口
- WebSocket實時數據推送
- 配置管理和設備管理

## 🚀 快速開始

### 環境要求
- Rust 1.70+
- Node.js 18+（前端）
- ESP-IDF 5.4+（ESP32開發）

### 安裝步驟

1. **克隆倉庫**
```bash
git clone https://github.com/gitstq/wifi-sense.git
cd wifi-sense
```

2. **安裝依賴**
```bash
# 安裝Rust依賴
cargo build

# 安裝前端依賴（可選）
cd wifi-sense-ui
npm install
```

3. **配置ESP32**
- 參考 `wifi-sense-esp32` 目錄下的說明文件
- 燒錄固件到ESP32-S3設備

4. **啟動服務**
```bash
cargo run
```

### 本地開發命令
- **運行服務**：`cargo run`
- **編譯專案**：`cargo build`
- **運行測試**：`cargo test`

## 📖 詳細使用指南

### API接口

#### 健康檢查
```bash
GET /health
```

#### 處理WiFi信號
```bash
POST /api/signal
Content-Type: application/json

{
  "timestamp": 1620000000,
  "rssi": -65,
  "csi_data": [1, 2, 3, 4, 5]
}
```

#### 獲取特徵
```bash
GET /api/features
```

#### 姿態估計
```bash
GET /api/pose
```

#### 生命體徵監測
```bash
GET /api/vital-signs
```

#### 存在檢測
```bash
GET /api/presence
```

### 典型使用場景

#### 智能家居
- 自動調節燈光和空調
- 檢測老人跌倒
- 監控家庭安全

#### 醫療健康
- 遠程監測患者生命體徵
- 睡眠質量分析
- 康復訓練監測

#### 安防監控
- 房間佔用檢測
- 異常行為識別
- 人員計數

## 💡 設計思路與迭代規劃

### 設計理念
- **隱私優先**：不使用攝像頭，保護用戶隱私
- **模組化設計**：便於擴展和定制
- **跨平台兼容**：支持不同硬件和操作系統
- **實時性能**：低延遲，實時響應

### 技術選型原因
- **Rust**：高性能、內存安全、跨平台
- **Axum**：輕量級、高性能的Web框架
- **SQLite**：輕量級嵌入式數據庫
- **ESP32-S3**：低功耗、WiFi支持、易於開發

### 後續功能迭代計劃
1. **v1.0.0**：基礎功能實現
2. **v1.1.0**：多節點支持和信號融合
3. **v1.2.0**：高級姿態識別和動作分類
4. **v1.3.0**：雲服務集成
5. **v2.0.0**：邊緣AI模型優化

### 社區貢獻方向
- 硬件支持擴展
- 算法優化
- 前端界面改進
- 文檔完善

## 📦 打包與部署指南

### 本地部署
1. 安裝依賴
2. 編譯專案
3. 配置硬件（ESP32-S3）
4. 啟動服務

### Docker部署
```bash
docker build -t wifi-sense .
docker run -p 8000:8000 wifi-sense
```

### 跨平台編譯
```bash
# Windows
target=x86_64-pc-windows-msvc cargo build --release

# macOS
target=x86_64-apple-darwin cargo build --release

# Linux
target=x86_64-unknown-linux-gnu cargo build --release
```

## 🤝 貢獻指南

### PR提交規範
- 遵循Angular提交規範
- 提交前運行測試
- 提供詳細的PR描述

### Issue反饋規則
- 清晰描述問題
- 提供復現步驟
- 包含系統環境信息

## 📄 開源協議說明

本專案採用MIT開源協議，詳見[LICENSE](LICENSE)文件。

---

# WiFi Sense - WiFi-based Human Sensing System

## 🎉 Project Introduction

WiFi Sense is a WiFi-based human sensing system that can realize real-time human pose estimation, vital signs monitoring, and presence detection by analyzing WiFi Channel State Information (CSI), without using cameras, thus protecting user privacy.

### Core Value
- **Privacy Protection**: No cameras, completely based on WiFi signals
- **24/7 Monitoring**: Not affected by lighting conditions, works in dark environments
- **Low-cost Deployment**: Utilizes existing WiFi networks, no additional hardware required
- **Multi-scenario Application**: Can be applied to smart homes, healthcare, security monitoring, etc.

### Self-developed Differentiation Highlights
- **High-performance Signal Processing**: Implemented in Rust language, fast processing speed, low memory usage
- **Multi-node Collaboration**: Supports multiple ESP32 nodes working simultaneously, improving coverage and accuracy
- **Lightweight AI Model**: Optimized for edge devices, no powerful computing resources required
- **Complete API Services**: Provides RESTful API and WebSocket real-time data push
- **Modular Design**: Easy to extend and customize, supports different hardware platforms

### Inspiration Source
This project is inspired by the RuView project on GitHub, referencing its product logic and pain points, but has been independently developed to achieve differentiated optimization.

## ✨ Core Features

### 1. WiFi Signal Collection and Processing
- Supports ESP32-S3 hardware for CSI data collection
- Supports obtaining RSSI data from existing WiFi routers
- Signal preprocessing, filtering, and feature extraction

### 2. Human Pose Estimation
- Real-time 17-key-point human pose estimation
- Multi-person tracking (supports up to 10 people)
- Pose recognition and action classification

### 3. Vital Signs Monitoring
- Respiration rate detection
- Heart rate monitoring
- Sleep quality analysis

### 4. Presence Detection
- Room occupancy detection
- People counting
- Activity area analysis

### 5. Multi-node Fusion
- Supports multiple ESP32 nodes working together
- Signal fusion algorithm improves accuracy
- Covers larger areas

### 6. System Services
- RESTful API interface
- WebSocket real-time data push
- Configuration management and device management

## 🚀 Quick Start

### Environment Requirements
- Rust 1.70+
- Node.js 18+ (frontend)
- ESP-IDF 5.4+ (ESP32 development)

### Installation Steps

1. **Clone the Repository**
```bash
git clone https://github.com/gitstq/wifi-sense.git
cd wifi-sense
```

2. **Install Dependencies**
```bash
# Install Rust dependencies
cargo build

# Install frontend dependencies (optional)
cd wifi-sense-ui
npm install
```

3. **Configure ESP32**
- Refer to the documentation in the `wifi-sense-esp32` directory
- Flash the firmware to ESP32-S3 device

4. **Start the Service**
```bash
cargo run
```

### Local Development Commands
- **Run the service**: `cargo run`
- **Build the project**: `cargo build`
- **Run tests**: `cargo test`

## 📖 Detailed Usage Guide

### API Interfaces

#### Health Check
```bash
GET /health
```

#### Process WiFi Signal
```bash
POST /api/signal
Content-Type: application/json

{
  "timestamp": 1620000000,
  "rssi": -65,
  "csi_data": [1, 2, 3, 4, 5]
}
```

#### Get Features
```bash
GET /api/features
```

#### Estimate Pose
```bash
GET /api/pose
```

#### Monitor Vital Signs
```bash
GET /api/vital-signs
```

#### Detect Presence
```bash
GET /api/presence
```

### Typical Use Cases

#### Smart Home
- Automatically adjust lighting and air conditioning
- Detect elderly falls
- Monitor home security

#### Healthcare
- Remote monitoring of patient vital signs
- Sleep quality analysis
- Rehabilitation training monitoring

#### Security Monitoring
- Room occupancy detection
- Abnormal behavior recognition
- People counting

## 💡 Design Concept and Iteration Plan

### Design Philosophy
- **Privacy First**: No cameras, protecting user privacy
- **Modular Design**: Easy to extend and customize
- **Cross-platform Compatibility**: Supports different hardware and operating systems
- **Real-time Performance**: Low latency, real-time response

### Technology Selection Reasons
- **Rust**: High performance, memory safety, cross-platform
- **Axum**: Lightweight, high-performance web framework
- **SQLite**: Lightweight embedded database
- **ESP32-S3**: Low power consumption, WiFi support, easy to develop

### Future Feature Iteration Plan
1. **v1.0.0**: Basic functionality implementation
2. **v1.1.0**: Multi-node support and signal fusion
3. **v1.2.0**: Advanced pose recognition and action classification
4. **v1.3.0**: Cloud service integration
5. **v2.0.0**: Edge AI model optimization

### Community Contribution Directions
- Hardware support expansion
- Algorithm optimization
- Frontend interface improvement
- Documentation enhancement

## 📦 Packaging and Deployment Guide

### Local Deployment
1. Install dependencies
2. Build the project
3. Configure hardware (ESP32-S3)
4. Start the service

### Docker Deployment
```bash
docker build -t wifi-sense .
docker run -p 8000:8000 wifi-sense
```

### Cross-platform Compilation
```bash
# Windows
target=x86_64-pc-windows-msvc cargo build --release

# macOS
target=x86_64-apple-darwin cargo build --release

# Linux
target=x86_64-unknown-linux-gnu cargo build --release
```

## 🤝 Contribution Guide

### PR Submission Guidelines
- Follow Angular commit conventions
- Run tests before submission
- Provide detailed PR description

### Issue Feedback Rules
- Clearly describe the problem
- Provide reproduction steps
- Include system environment information

## 📄 Open Source License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.