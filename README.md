🛡️ Insurance Platform DApp
A decentralized insurance platform built on the Internet Computer Protocol (ICP). 
This project demonstrates a basic DApp setup using the Dfinity SDK (dfx) with canisters, enabling decentralized backend logic and secure web-based frontend.

🚀 Features

✅ Decentralized insurance smart contracts

🔐 Identity and authentication via Internet Identity

📜 Backend powered by Motoko/Rust (customizable)

🌐 Frontend hosted and served from Internet Computer

💡 Clean starter setup for faster development

Project Structure

insurance_platform/
├── src/
│   ├── backend/       # Motoko or Rust-based canister logic
│   └── frontend/      # Frontend UI (HTML/CSS/JS or React)
├── dfx.json           # DFX config file
├── README.md          # Project documentation
└── package.json       # Node dependencies (frontend)

🧑‍💻 How to Run Locally
Prerequisites
Node.js ≥ 16.x

DFX SDK: Install Guide

1. Clone the Repo
   
git clone https://github.com/KhushiGanesh/insurance_platform.git
cd insurance_platform

2. Start the Local IC Replica
   
dfx start --background

3. Deploy Your Canisters
   
dfx deploy

Access your DApp at:
http://localhost:4943?canisterId=<your_canister_id>

4. Run Frontend Server (Optional)
   
npm run generate  # (generates new candid bindings)

npm start

This starts the UI at: http://localhost:8080

🌍 Deployment

To deploy this DApp to the Internet Computer mainnet:

dfx deploy --network ic

Make sure to configure dfx.json and environment variables as needed.

📚 Resources

Quickstart Guide

Motoko Docs

DFX CLI Reference

🧪 Notes
Customize your smart contract logic in src/backend/

For production, make sure to disable local root key fetching in frontend

If you're not using dfx for deployment, modify DFX_NETWORK accordingly



📄 License

This project is licensed under the MIT License.

📬 Contact

Created with ❤️ by @KhushiGanesh




