use alloy_sol_types::sol;

sol! {
    struct PublicValuesStruct {
        bytes timestamp;
        bytes PCR0;
        bytes PCR1;
        bytes PCR2;
        bytes PCR16;
        bytes image_id;
        bytes pub_key;
        bytes pub_key_attestation;
        bytes user_data_size;
        bytes user_data;
        bytes public_key_len;
    }
}
